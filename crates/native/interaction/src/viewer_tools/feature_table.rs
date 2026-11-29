//! The attribute table's columns and rows (docs/adr/0199 §4; the web's
//! `model/featureTable.ts`), read from a layer's objects and fields for the
//! core's `ops::feature_table`, which shows and orders them. Columns: Tür,
//! the layer's fields (their aliases, in order), then the keys no field
//! names (the natural order). A field's cell shows its value as the field
//! displays it (a code its label, Evet/Hayır, GG.AA.YYYY) and sorts by its
//! canonical text (a value list by its label); a value that does not keep
//! the field's rules shows as written, with the reason, and sorts last. The
//! panel is the desktop's `features`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use kentos_commands::{
    CellKind, Entity, LayerField, LayerFieldKind, WorkbookColumn, WorkbookSheet, check_value,
    display_value, trim_white,
};
use kentos_geometry_core::ops::feature_table::{Cell, Column, Row};
use kentos_geometry_core::ops::point_editor::natural_order;

use crate::data_search::kind_name;

/// A column of the table: the attribute's key (none: Tür), its header, its
/// field, how it sorts (the core's column).
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureColumn {
    pub key: Option<String>,
    pub label: String,
    pub field: Option<LayerField>,
    pub order: &'static str,
}

impl FeatureColumn {
    /// The core's column: its order, and whether the search looks in it (not Tür).
    pub fn core(&self) -> Column {
        Column {
            order: self.order.to_owned(),
            searched: self.key.is_some(),
        }
    }
}

/// How a field's values are ordered: a value list by its labels (what is
/// seen), else by its kind.
pub fn order_of(f: &LayerField) -> &'static str {
    if f.values.as_ref().is_some_and(|v| !v.is_empty()) {
        return "text";
    }
    match f.kind {
        LayerFieldKind::Integer | LayerFieldKind::BigInt | LayerFieldKind::Decimal => "number",
        // ISO texts: their order is time's (docs/adr/0412 §3).
        LayerFieldKind::Date | LayerFieldKind::DateTime | LayerFieldKind::Time => "date",
        // A time stamp by its moment in UTC (docs/adr/0629 §3).
        LayerFieldKind::Instant => "instant",
        LayerFieldKind::Boolean => "boolean",
        LayerFieldKind::Text
        | LayerFieldKind::Uuid
        | LayerFieldKind::Json
        | LayerFieldKind::Binary => "text",
    }
}

/// The table's cells of a field whose values are another layer's codes (a form's list from another
/// layer, docs/adr/0404): shown and sorted by their labels, each code of a multiple field on its own
/// (docs/adr/0408); a code with no label stays as it is. `labels`: the field's name and its codes'
/// labels.
pub fn show_labels(table: &mut FeatureTable, labels: &[(String, BTreeMap<String, String>)]) {
    for (name, codes) in labels {
        let Some(j) = table
            .columns
            .iter()
            .position(|c| c.key.as_deref() == Some(name.as_str()))
        else {
            continue;
        };
        let many = table.columns[j].field.as_ref().is_some_and(|f| f.multiple);
        for (i, row) in table.rows.iter_mut().enumerate() {
            if table.problems.contains_key(&(i, j)) {
                continue;
            }
            let cell = &mut row.cells[j];
            if cell.shown.is_empty() {
                continue;
            }
            let label = |code: &str| codes.get(code).cloned().unwrap_or_else(|| code.to_owned());
            let shown = if many {
                cell.shown
                    .split(kentos_commands::MULTIPLE_JOIN)
                    .map(label)
                    .collect::<Vec<_>>()
                    .join(kentos_commands::MULTIPLE_JOIN)
            } else {
                label(&cell.shown)
            };
            cell.key = Some(shown.clone());
            cell.shown = shown;
        }
    }
}

/// A field's cell: what it shows, its sort key, and why its value does not
/// keep the field's rules (when it does not).
pub fn field_cell(f: &LayerField, raw: Option<&str>) -> (Cell, Option<String>) {
    match check_value(f, raw.unwrap_or_default()) {
        Err(r) => (
            Cell {
                shown: raw.unwrap_or_default().to_owned(),
                key: None,
            },
            Some(r.message),
        ),
        Ok(v) if v.is_empty() => (Cell::default(), None),
        Ok(v) => {
            let shown = display_value(f, &v);
            let listed = f.values.as_ref().is_some_and(|l| !l.is_empty());
            let key = if listed { shown.clone() } else { v };
            (
                Cell {
                    shown,
                    key: Some(key),
                },
                None,
            )
        }
    }
}

/// The columns a layer's table has: Tür, its fields, then the other keys its
/// objects carry (the natural order).
pub fn feature_columns(fields: &[LayerField], entities: &[&Entity]) -> Vec<FeatureColumn> {
    let named: BTreeSet<&str> = fields.iter().map(|f| f.name.as_str()).collect();
    let mut others: Vec<String> = Vec::new();
    let mut seen = BTreeSet::new();
    for e in entities {
        for k in e.base().attrs.keys() {
            if !named.contains(k.as_str()) && seen.insert(k.clone()) {
                others.push(k.clone());
            }
        }
    }
    let mut columns = vec![FeatureColumn {
        key: None,
        label: "Tür".to_owned(),
        field: None,
        order: "text",
    }];
    columns.extend(fields.iter().map(|f| FeatureColumn {
        key: Some(f.name.clone()),
        label: f.label().to_owned(),
        field: Some(f.clone()),
        order: order_of(f),
    }));
    columns.extend(natural_order(&others).into_iter().map(|i| FeatureColumn {
        key: Some(others[i as usize].clone()),
        label: others[i as usize].clone(),
        field: None,
        order: "text",
    }));
    columns
}

/// The table read from a layer: its columns, the core's rows (the objects'
/// order), and why a cell's value does not keep its field's rules, by row
/// and column.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeatureTable {
    pub columns: Vec<FeatureColumn>,
    pub rows: Vec<Row>,
    pub problems: HashMap<(usize, usize), String>,
}

/// The table of `entities` (a layer's objects in the drawing's order) under
/// `fields`: each object's cells, whether it is selected, in the view, and
/// kept by the expression filter (`passes`, none: every one).
pub fn feature_table_of(
    fields: &[LayerField],
    entities: &[&Entity],
    selected: &dyn Fn(&Entity) -> bool,
    in_view: &dyn Fn(&Entity) -> bool,
    passes: Option<&[bool]>,
) -> FeatureTable {
    let columns = feature_columns(fields, entities);
    let mut problems = HashMap::new();
    let rows = entities
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let cells = columns
                .iter()
                .enumerate()
                .map(|(j, c)| {
                    let Some(key) = &c.key else {
                        let kind = kind_name(e).to_owned();
                        return Cell {
                            shown: kind.clone(),
                            key: Some(kind),
                        };
                    };
                    let raw = e.base().attrs.get(key).map(String::as_str);
                    match &c.field {
                        Some(f) => {
                            let (cell, problem) = field_cell(f, raw);
                            if let Some(p) = problem {
                                problems.insert((i, j), p);
                            }
                            cell
                        }
                        None => Cell {
                            shown: raw.unwrap_or_default().to_owned(),
                            key: raw
                                .map(trim_white)
                                .filter(|v| !v.is_empty())
                                .map(str::to_owned),
                        },
                    }
                })
                .collect();
            Row {
                cells,
                selected: selected(e),
                in_view: in_view(e),
                passes: passes.is_none_or(|p| p.get(i).copied().unwrap_or(false)),
            }
        })
        .collect();
    FeatureTable {
        columns,
        rows,
        problems,
    }
}

/// Whether a field writes its values' labels (a value list).
fn listed(f: &LayerField) -> bool {
    f.values.as_ref().is_some_and(|v| !v.is_empty())
}

/// The table as a workbook's sheet (docs/adr/0223 §3; the web's
/// `featureSheet`): its rows `shown`, in that order; its columns Tür, the
/// fields by their names and the other keys, a field's written by its kind
/// (a whole number a number with no fraction digits, a decimal one with the
/// field's, a date, yes or no; a value list's labels and text as text), the
/// others text. A cell: Tür the object's kind; a field's value its canonical
/// text (a value list's label), one that does not keep its field's rules as
/// written; another key's as written.
pub fn workbook_sheet(table: &FeatureTable, shown: &[usize], name: &str) -> WorkbookSheet {
    let all: Vec<usize> = (0..table.columns.len()).collect();
    workbook_sheet_of(table, shown, name, &all)
}

/// [`workbook_sheet`] with only the model's columns `kept` (in that order): what the table lets out of
/// itself (docs/adr/0546 §1), a hidden or withheld column nowhere in the sheet.
pub fn workbook_sheet_of(
    table: &FeatureTable,
    shown: &[usize],
    name: &str,
    kept: &[usize],
) -> WorkbookSheet {
    let columns = kept
        .iter()
        .filter_map(|&j| table.columns.get(j))
        .map(|c| {
            let (kind, decimals) = match &c.field {
                Some(f) if listed(f) => (CellKind::Text, None),
                Some(f) => match f.kind {
                    LayerFieldKind::Integer => (CellKind::Number, Some(0)),
                    LayerFieldKind::Decimal => (CellKind::Number, f.scale),
                    LayerFieldKind::Date => (CellKind::Date, None),
                    LayerFieldKind::Boolean => (CellKind::Boolean, None),
                    // A big integer stays its digits: a sheet's number is a double (docs/adr/0629 §3).
                    LayerFieldKind::Text
                    | LayerFieldKind::BigInt
                    | LayerFieldKind::DateTime
                    | LayerFieldKind::Instant
                    | LayerFieldKind::Time
                    | LayerFieldKind::Uuid
                    | LayerFieldKind::Json
                    | LayerFieldKind::Binary => (CellKind::Text, None),
                },
                None => (CellKind::Text, None),
            };
            WorkbookColumn {
                name: c.key.clone().unwrap_or_else(|| "Tür".to_owned()),
                kind,
                decimals,
            }
        })
        .collect();
    let rows = shown
        .iter()
        .filter_map(|&i| Some((i, table.rows.get(i)?)))
        .map(|(i, row)| {
            kept.iter()
                .filter_map(|&j| Some((j, row.cells.get(j)?)))
                .map(|(j, cell)| match (&table.columns[j].field, &cell.key) {
                    (Some(f), Some(key)) if !listed(f) && !table.problems.contains_key(&(i, j)) => {
                        key.clone()
                    }
                    _ => cell.shown.clone(),
                })
                .collect()
        })
        .collect();
    WorkbookSheet {
        name: name.to_owned(),
        columns,
        rows,
    }
}

/// The model's columns the table shows: all but those the reader `hidden` (by attribute key; the Tür column,
/// which has none, is never hidden).
pub fn visible_columns(table: &FeatureTable, hidden: &BTreeSet<String>) -> Vec<usize> {
    table
        .columns
        .iter()
        .enumerate()
        .filter(|(_, c)| c.key.as_deref().is_none_or(|k| !hidden.contains(k)))
        .map(|(j, _)| j)
        .collect()
}

/// What the table lets out of itself (docs/adr/0546 §1): the columns it shows, less the ones a form marks
/// `redact`; and the headers of the latter, for the sentence that says they stayed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outgoing {
    /// The model's columns written to a copy, a file or a chart, in the table's order.
    pub columns: Vec<usize>,
    /// The headers of the shown columns left out because they are redacted.
    pub withheld: Vec<String>,
}

/// The columns that may leave the table: shown (not in `hidden`) and not named in `redacted` (the layer fields'
/// keys and names a form marks `redact`). A hidden column is left out silently, a redacted one is counted in
/// `withheld`.
pub fn outgoing_columns(
    table: &FeatureTable,
    hidden: &BTreeSet<String>,
    redacted: &[String],
) -> Outgoing {
    let mut out = Outgoing::default();
    let named = |n: &str| redacted.iter().any(|r| r == n);
    for j in visible_columns(table, hidden) {
        let c = &table.columns[j];
        let secret = c.key.as_deref().is_some_and(named)
            || c.field
                .as_ref()
                .is_some_and(|f| named(&f.name) || named(f.label()));
        if secret {
            out.withheld.push(c.label.clone());
        } else {
            out.columns.push(j);
        }
    }
    out
}

/// A cell's text in a copy: tabs and line breaks become spaces, so a cell stays one cell.
fn flat(text: &str) -> String {
    text.chars()
        .map(|c| {
            if matches!(c, '\t' | '\n' | '\r') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// The rows `shown` as tab-separated lines (docs/adr/0546 §1; Yapıştır reads them back): a header line of the
/// attributes' keys, then each row's cells as the table shows them; only the model's columns `kept`, and not
/// Tür, which no field holds.
pub fn copy_text(table: &FeatureTable, shown: &[usize], kept: &[usize]) -> String {
    let columns: Vec<usize> = kept
        .iter()
        .copied()
        .filter(|&j| table.columns.get(j).is_some_and(|c| c.key.is_some()))
        .collect();
    let mut lines = vec![
        columns
            .iter()
            .map(|&j| flat(table.columns[j].key.as_deref().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("\t"),
    ];
    for &i in shown {
        let Some(row) = table.rows.get(i) else {
            continue;
        };
        lines.push(
            columns
                .iter()
                .map(|&j| flat(row.cells.get(j).map_or("", |c| c.shown.as_str())))
                .collect::<Vec<_>>()
                .join("\t"),
        );
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use kentos_commands::{EntityBase, FieldChoice, PointEntity, Vec2};

    fn point(attrs: &[(&str, &str)]) -> Entity {
        Entity::Point(PointEntity {
            base: EntityBase {
                look: Default::default(),
                id: 1,
                layer_id: "a".into(),
                color: None,
                attrs: attrs
                    .iter()
                    .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                    .collect(),
                label: None,
                symbol: None,
                line_weight: None,
                label_pins: Vec::new(),
                attachments: Vec::new(),
            },
            p: Vec2 { x: 0.0, y: 0.0 },
            z: None,
            parts: None,
        })
    }

    /// The same table the web's model test reads (model/featureTable.test.ts).
    #[test]
    fn a_layers_table_has_its_fields_then_the_other_keys_and_the_cells_as_the_fields_show_them() {
        let fields = vec![
            LayerField {
                values: Some(vec![
                    FieldChoice {
                        code: "K".into(),
                        label: "Konut".into(),
                        retired: false,
                        description: None,
                        from: None,
                        until: None,
                    },
                    FieldChoice {
                        code: "T".into(),
                        label: "Ticaret".into(),
                        retired: false,
                        description: None,
                        from: None,
                        until: None,
                    },
                ]),
                ..LayerField::new("Kullanım", LayerFieldKind::Text)
            },
            LayerField {
                alias: Some("Kat sayısı".into()),
                ..LayerField::new("Kat", LayerFieldKind::Integer)
            },
            LayerField::new("Tarih", LayerFieldKind::Date),
        ];
        let a = point(&[
            ("Kat", "+03"),
            ("Kullanım", "T"),
            ("Tarih", "7.10.2026"),
            ("not 10", "x"),
            ("Not 2", " "),
        ]);
        let b = point(&[("Kat", "3a"), ("Ada", "101")]);
        let t = feature_table_of(&fields, &[&a, &b], &|_| true, &|_| false, None);
        let headers: Vec<&str> = t.columns.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(
            headers,
            [
                "Tür",
                "Kullanım",
                "Kat sayısı",
                "Tarih",
                "Ada",
                "Not 2",
                "not 10"
            ]
        );
        let orders: Vec<&str> = t.columns.iter().map(|c| c.order).collect();
        assert_eq!(
            orders,
            ["text", "text", "number", "date", "text", "text", "text"]
        );
        let shown = |r: usize| -> Vec<(String, Option<String>)> {
            t.rows[r]
                .cells
                .iter()
                .map(|c| (c.shown.clone(), c.key.clone()))
                .collect()
        };
        let s = |v: &str| v.to_owned();
        assert_eq!(
            shown(0),
            [
                (s("Nokta"), Some(s("Nokta"))),
                (s("Ticaret"), Some(s("Ticaret"))),
                (s("3"), Some(s("3"))),
                (s("07.10.2026"), Some(s("2026-10-07"))),
                (s(""), None),
                (s(" "), None),
                (s("x"), Some(s("x"))),
            ]
        );
        assert_eq!(shown(1)[2], (s("3a"), None));
        assert!(t.problems[&(1, 2)].contains("tam sayı ister"));
        assert_eq!(t.problems.len(), 1);
        assert!(t.rows[0].selected && !t.rows[0].in_view && t.rows[0].passes);
    }

    fn secret_table() -> FeatureTable {
        let fields = vec![
            LayerField::new("Ad", LayerFieldKind::Text),
            LayerField::new("Gizli no", LayerFieldKind::Text),
            LayerField::new("Kat", LayerFieldKind::Integer),
        ];
        let a = point(&[("Ad", "Ev\t1"), ("Gizli no", "123"), ("Kat", "3")]);
        let b = point(&[("Ad", "Dükkân"), ("Gizli no", "456"), ("Kat", "1")]);
        feature_table_of(&fields, &[&a, &b], &|_| false, &|_| false, None)
    }

    #[test]
    fn hidden_columns_leave_the_view_and_redacted_ones_leave_everything_that_goes_out() {
        let t = secret_table();
        let none = BTreeSet::new();
        assert_eq!(visible_columns(&t, &none), [0, 1, 2, 3]);
        let hidden: BTreeSet<String> = ["Kat".to_owned()].into();
        assert_eq!(visible_columns(&t, &hidden), [0, 1, 2]);
        // Tür is never hidden, even by a key that is its label.
        let kind: BTreeSet<String> = ["Tür".to_owned()].into();
        assert_eq!(visible_columns(&t, &kind), [0, 1, 2, 3]);
        let out = outgoing_columns(&t, &hidden, &["Gizli no".to_owned()]);
        assert_eq!(out.columns, [0, 1]);
        assert_eq!(out.withheld, ["Gizli no"]);
        // A column both hidden and redacted is hidden: nothing to say about it.
        let both: BTreeSet<String> = ["Gizli no".to_owned()].into();
        let out = outgoing_columns(&t, &both, &["Gizli no".to_owned()]);
        assert_eq!(out.columns, [0, 1, 3]);
        assert!(out.withheld.is_empty());
    }

    #[test]
    fn a_copy_and_a_sheet_hold_the_kept_columns_of_the_rows_shown_in_their_order() {
        let t = secret_table();
        let out = outgoing_columns(&t, &BTreeSet::new(), &["Gizli no".to_owned()]);
        // Row 1 first (the table sorted it so), Tür out of the copy, the tab in a value flattened.
        let text = copy_text(&t, &[1, 0], &out.columns);
        assert_eq!(text, "Ad\tKat\nDükkân\t1\nEv 1\t3");
        let sheet = workbook_sheet_of(&t, &[1, 0], "Tablo", &out.columns);
        let names: Vec<&str> = sheet.columns.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Tür", "Ad", "Kat"]);
        assert_eq!(sheet.rows[0], ["Nokta", "Dükkân", "1"]);
        assert!(
            sheet
                .rows
                .iter()
                .flatten()
                .all(|v| v != "123" && v != "456")
        );
        // The whole table is the same sheet as before.
        let all = workbook_sheet(&t, &[0, 1], "Tablo");
        assert_eq!(all.columns.len(), 4);
        assert_eq!(all.rows[1], ["Nokta", "Dükkân", "456", "1"]);
    }
}
