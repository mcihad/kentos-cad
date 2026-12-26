//! A layer's fields in the panel.

use super::*;

/// Öznitelikler's form of a layer's fields:
/// a row per field, in order, its alias and a
/// mark when it is required; a value list and yes or no in a list, anything
/// else in a cell showing the value as the field displays it; a value the
/// field refuses as written, why under it in the warning colour. Written
/// through `cad.entities.set` (“Değiştir”), which checks the value by the
/// same rules. `field_of` names what a field's editor writes (an object's attribute).
pub(crate) fn field_rows(
    field_of: &dyn Fn(&str) -> Field,
    base: &kentos_commands::EntityBase,
    fields: &[kentos_commands::LayerField],
    locked: bool,
) -> Vec<Row> {
    use kentos_commands::{LayerFieldKind, check_value, display_value};
    let mut rows = Vec::new();
    for f in fields {
        let raw = base.attrs.get(&f.name).cloned().unwrap_or_default();
        let checked = check_value(f, &raw);
        let (value, shown) = match &checked {
            Ok(v) => (v.clone(), display_value(f, v)),
            Err(_) => (raw.clone(), raw.clone()),
        };
        let field = field_of(&f.name);
        let listed =
            f.kind == LayerFieldKind::Boolean || f.values.as_ref().is_some_and(|v| !v.is_empty());
        let editor = if locked {
            None
        } else if listed {
            let pairs: Vec<(String, String)> = match &f.values {
                // A retired value only for the object holding it.
                Some(list) if !list.is_empty() => f
                    .offered_values(&raw)
                    .into_iter()
                    .map(|c| (c.code, c.label))
                    .collect(),
                _ => vec![
                    ("true".to_owned(), "Evet".to_owned()),
                    ("false".to_owned(), "Hayır".to_owned()),
                ],
            };
            let pick = |label: String, code: String, chosen: bool| Choice::Pick {
                label,
                swatch: None,
                icon: None,
                wide: false,
                chosen,
                enabled: true,
                message: Message::Cad(crate::cad::Event::Properties(Event::Commit(
                    field.clone(),
                    code,
                ))),
            };
            let mut items = vec![pick("—".to_owned(), String::new(), value.is_empty())];
            items.extend(
                pairs
                    .into_iter()
                    .map(|(code, label)| pick(label, code.clone(), code == value)),
            );
            Some(Editor::Select {
                text: if shown.is_empty() {
                    "—".to_owned()
                } else {
                    shown.clone()
                },
                swatch: None,
                icon: None,
                items,
            })
        } else {
            Some(Editor::Text(field))
        };
        rows.push(Row {
            label: Cow::Owned(if f.required {
                format!("{} *", f.label())
            } else {
                f.label().to_owned()
            }),
            value: shown,
            numeric: f.kind.is_number() && !listed,
            unit: None,
            editor,
            note: false,
            warn: false,
            thumb: None,
            source: None,
            full: None,
            held: locked,
        });
        if let Err(refused) = checked {
            rows.push(Row {
                warn: true,
                ..Row::note(&refused.message)
            });
        }
    }
    rows
}
