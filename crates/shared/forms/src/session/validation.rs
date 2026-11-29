//! A record validated: its values, rules and unique keys (session.rs's Prepared).

use super::*;

impl Prepared {
    /// What is wrong with the record, in the form's order: errors and the soft checks' warnings. The
    /// record is judged as it is; [`Prepared::complete`] it first.
    pub fn validate(&self, attrs: &Attrs, object: &Object) -> Vec<FormIssue> {
        self.validate_at(attrs, object, Moment::Save)
    }

    /// [`Prepared::validate`] asking the checks of `moment` (docs/adr/0438 §2): as the value changes
    /// the checks without a moment, on saving those asked on saving too, on a workflow step every one.
    /// The layer's record rules are asked whatever the moment.
    pub fn validate_at(&self, attrs: &Attrs, object: &Object, moment: Moment) -> Vec<FormIssue> {
        self.validate_left(attrs, object, moment, &Left::new())
    }

    /// [`Prepared::validate_at`] with the items the user already left (docs/adr/0760 §1): a check kept
    /// for leaving its field is asked as the value changes once its item is among them.
    pub fn validate_left(
        &self,
        attrs: &Attrs,
        object: &Object,
        moment: Moment,
        left: &Left,
    ) -> Vec<FormIssue> {
        let object = &*self.seen(object);
        let states = self.flags(attrs, object);
        let draft = self.in_draft(attrs);
        let subtype = self.subtype(attrs);
        let mut issues = Vec::new();
        for (node, state) in self.items.iter().zip(&states) {
            if let (Some(bounds), Some(held), true) =
                (&node.attachments, &object.attachments, state.shown)
            {
                issues.extend(attachment_issues(
                    &node.id,
                    bounds,
                    held.counted(bounds.accept),
                ));
            }
            // How many objects refer to the record, the submission's children too (docs/adr/0444 §1);
            // judged where its attachments are, by a command over a whole record.
            if let (Some(c), Some(related), true, true) = (
                &node.counted,
                &node.related,
                state.shown,
                object.attachments.is_some() && object.uid.is_some(),
            ) {
                let more = object
                    .added
                    .get(&added_key(&c.layer, &c.field))
                    .copied()
                    .unwrap_or(0);
                let count =
                    (related.of(attrs, object).len() as i64 + i64::from(more)).max(0) as u32;
                issues.extend(related_issues(&node.id, c, count));
            }
            let Some(b) = &node.field else { continue };
            if !state.shown {
                continue;
            }
            let field = &self.fields[b.index];
            let label = b.item.label.as_deref().unwrap_or(field.label());
            let at = |code: &str, severity: FormSeverity, rule: Option<String>, message: String| {
                issue(
                    code,
                    severity,
                    Some(&node.id),
                    Some(field.key()),
                    rule.as_deref(),
                    message,
                )
            };
            let value = attrs.get(&field.name).map_or("", |v| trim_white(v));
            if value.is_empty() {
                if state.required {
                    // A draft keeps the form's own requirements as warnings; the layer's and the
                    // subtype's refuse all the same (docs/adr/0432).
                    let dataset = field.required
                        || subtype.is_some_and(|t| {
                            t.fields
                                .iter()
                                .any(|r| r.required && r.field == field.key())
                        });
                    if draft && !dataset {
                        issues.push(at(
                            codes::REQUIRED,
                            FormSeverity::Warning,
                            None,
                            format!("“{label}” zorunlu; taslakta boş kalabilir, ilerletmeden önce doldurun."),
                        ));
                    } else {
                        issues.push(at(
                            codes::REQUIRED,
                            FormSeverity::Error,
                            None,
                            format!("“{label}” zorunlu; doldurun."),
                        ));
                    }
                }
                continue;
            }
            let canonical = match check_loose(field, value) {
                Ok(v) => v,
                Err(r) => {
                    issues.push(at(
                        codes::VALUE_INVALID,
                        FormSeverity::Error,
                        None,
                        r.message,
                    ));
                    continue;
                }
            };
            if crate::widget_of(&b.item, field) == FormWidget::Color && !crate::is_colour(value) {
                issues.push(at(
                    codes::COLOR_INVALID,
                    FormSeverity::Error,
                    None,
                    crate::colour_message(label, value),
                ));
                continue;
            }
            let held: Vec<&str> = if field.multiple {
                field.codes_of(&canonical)
            } else {
                vec![canonical.as_str()]
            };
            if let Some(list) = &b.lookup {
                let offered = list.offered(attrs, object);
                if held
                    .iter()
                    .any(|code| !offered.iter().any(|r| r.code == *code))
                {
                    issues.push(at(
                        codes::LOOKUP_MISSING,
                        FormSeverity::Error,
                        Some("lookup".into()),
                        format!("“{label}” için “{value}” listede yok; listeden seçin."),
                    ));
                    continue;
                }
                // A code more than one object holds (docs/adr/0439 §4).
                if list.policy != kentos_contracts::LookupDuplicates::First
                    && let Some((code, n)) = held
                        .iter()
                        .find_map(|c| list.duplicated(c).map(|n| (*c, n)))
                {
                    let refused = list.policy == kentos_contracts::LookupDuplicates::Refuse;
                    issues.push(at(
                        codes::LOOKUP_DUPLICATE,
                        if refused {
                            FormSeverity::Error
                        } else {
                            FormSeverity::Warning
                        },
                        Some("lookup".into()),
                        if refused {
                            format!(
                                "“{label}” için “{code}” listenin katmanında {n} kayıtta var; anahtar tekil değil, başka bir değer seçin ya da kaynağı düzeltin."
                            )
                        } else {
                            format!(
                                "“{label}” için “{code}” listenin katmanında {n} kayıtta var; ilkininki alındı. Kaynağı düzeltin ya da yinelenen kuralını seçin."
                            )
                        },
                    ));
                    if refused {
                        continue;
                    }
                }
                // The copy's source changed after the copy (docs/adr/0439 §3).
                if !field.multiple && list.stale(attrs, &canonical) {
                    issues.push(at(
                        codes::LOOKUP_STALE,
                        FormSeverity::Warning,
                        Some("lookup.stamp".into()),
                        format!(
                            "“{label}” için kopyalanan değerler kaynakta değişti; değeri yeniden seçerek güncelleyin."
                        ),
                    ));
                }
            }
            // A multiple field's codes are asked one by one (docs/adr/0408 §2).
            let codes: Vec<&str> = if field.multiple {
                field.codes_of(&canonical)
            } else {
                vec![canonical.as_str()]
            };
            if let Some(choices) = &b.choices
                && codes.iter().any(|code| {
                    choices
                        .iter()
                        .find(|(c, _)| c == code)
                        .is_some_and(|(_, e)| !holds(e, attrs, object))
                })
            {
                issues.push(at(
                    codes::CHOICE_FILTERED,
                    FormSeverity::Error,
                    Some("choiceFilter".into()),
                    format!("“{label}” için “{value}” bu kayıtta seçilemez; listeden seçin."),
                ));
                continue;
            }
            for (i, (check, expr)) in b.item.checks.iter().zip(&b.checks).enumerate() {
                if self.asked(check.on, moment, &node.id, left) && !holds(expr, attrs, object) {
                    let (code, severity) = if check.warning {
                        (codes::CHECK_WARNING, FormSeverity::Warning)
                    } else {
                        (codes::CHECK_FAILED, FormSeverity::Error)
                    };
                    issues.push(at(
                        code,
                        severity,
                        Some(format!("checks/{i}")),
                        check.message.clone(),
                    ));
                }
            }
        }
        for broken in self.rules.broken(&self.fields, None, attrs, object) {
            let item = broken
                .field
                .and_then(|f| self.fields.iter().position(|x| x.key() == f.key()))
                .and_then(|i| self.item_of(i));
            issues.push(issue(
                codes::LAYER_RULE,
                if broken.rule.warning {
                    FormSeverity::Warning
                } else {
                    FormSeverity::Error
                },
                item,
                broken.field.map(|f| f.key()),
                Some(&format!("rules/{}", broken.rule.id)),
                broken.rule.message.clone(),
            ));
        }
        for broken in self.table.broken(&self.fields, None, attrs) {
            let item = broken
                .field
                .and_then(|f| self.fields.iter().position(|x| x.key() == f.key()))
                .and_then(|i| self.item_of(i));
            issues.push(issue(
                codes::LAYER_RULE,
                FormSeverity::Error,
                item,
                broken.field.map(|f| f.key()),
                Some(&format!("table/{}", broken.at)),
                broken.message,
            ));
        }
        issues
    }

    /// The record with the form's plain and expression defaults in its empty fields and its
    /// calculations: a new record's values ([`Prepared::complete`] with `new`).
    pub fn with_defaults(&self, attrs: &Attrs, object: &Object) -> Attrs {
        self.complete(attrs, object, true).0
    }

    /// Whether the record's unique fields keep their uniqueness among `others` (the layer's other
    /// objects' attributes): a `form_unique` error for each that does not, then for each unique constraint of the bound
    /// table whose values another record holds (docs/adr/0755 §5).
    pub fn unique_issues<'a>(
        &self,
        attrs: &Attrs,
        object: &Object,
        others: impl Iterator<Item = &'a Attrs>,
    ) -> Vec<FormIssue> {
        let others: Vec<&Attrs> = others.collect();
        let mut issues = self.field_unique_issues(attrs, object, &others);
        issues.extend(self.table_unique_issues(attrs, &others));
        issues.extend(self.index_unique_issues(attrs, &others));
        issues
    }

    /// The layer's unique indexes among `others` (docs/adr/0758 §3): an empty value is none, and a set with one is not
    /// compared unless the index takes empty values as the same. Told on the index's first field the form shows (its
    /// first field when it shows none).
    pub(super) fn index_unique_issues(&self, attrs: &Attrs, others: &[&Attrs]) -> Vec<FormIssue> {
        let mut issues = Vec::new();
        for x in &self.keys {
            let fields: Vec<(usize, &LayerField)> = x
                .fields
                .iter()
                .filter_map(|k| self.fields.iter().enumerate().find(|(_, f)| f.key() == k))
                .collect();
            if fields.len() != x.fields.len() || fields.is_empty() {
                continue;
            }
            let only: Vec<&LayerField> = fields.iter().map(|(_, f)| *f).collect();
            let Some(mine) =
                kentos_contracts::index_values(x, &only, |n| attrs.get(n).map(String::as_str))
            else {
                continue;
            };
            // Another record holds the same set: the same value in every field, empty where this one is.
            let held = others.iter().any(|o| {
                only.iter().zip(&mine).all(|(f, v)| {
                    o.get(&f.name)
                        .map(String::as_str)
                        .filter(|s| !trim_white(s).is_empty())
                        == *v
                })
            });
            if !held {
                continue;
            }
            let said = |v: &Option<&str>| v.map_or("boş".to_owned(), |s| format!("“{s}”"));
            let shown = fields
                .iter()
                .find(|(i, _)| self.bound().any(|(_, b)| b.index == *i))
                .copied()
                .unwrap_or(fields[0]);
            let message = if fields.len() == 1 {
                format!(
                    "“{}” katmanda tekil olmalı (“{}” dizini); {} başka bir kayıtta var.",
                    shown.1.label(),
                    x.name,
                    said(&mine[0])
                )
            } else {
                format!(
                    "{} katmanda birlikte tekil olmalı (“{}” dizini); ({}) başka bir kayıtta var.",
                    fields
                        .iter()
                        .map(|(_, f)| format!("“{}”", f.label()))
                        .collect::<Vec<_>>()
                        .join(", "),
                    x.name,
                    mine.iter().map(said).collect::<Vec<_>>().join(", ")
                )
            };
            issues.push(issue(
                codes::UNIQUE,
                FormSeverity::Error,
                self.item_of(shown.0),
                Some(shown.1.key()),
                Some("index/unique"),
                message,
            ));
        }
        issues
    }

    /// The bound table's unique constraints among `others`, SQL's way: a set of values with an empty one (NULL) is not
    /// compared unless the constraint takes NULLs as the same; an empty text is a value. A one-column constraint over a
    /// field the layer keeps unique itself is said by it, but for an empty text.
    pub(super) fn table_unique_issues(&self, attrs: &Attrs, others: &[&Attrs]) -> Vec<FormIssue> {
        let mut issues = Vec::new();
        for u in &self.table_uniques {
            let fields: Vec<(usize, &LayerField)> = u
                .columns
                .iter()
                .filter_map(|c| self.fields.iter().enumerate().find(|(_, f)| f.name == *c))
                .collect();
            if fields.len() != u.columns.len() || fields.is_empty() {
                continue;
            }
            let values: Vec<Option<&String>> =
                fields.iter().map(|(_, f)| attrs.get(&f.name)).collect();
            if !u.nulls_equal && values.iter().any(Option::is_none) {
                continue;
            }
            if let ([(i, f)], [Some(v)]) = (fields.as_slice(), values.as_slice())
                && !trim_white(v).is_empty()
                && (f.unique || self.bound().any(|(_, b)| b.index == *i && b.item.unique))
            {
                continue;
            }
            let taken = others.iter().any(|o| {
                fields
                    .iter()
                    .zip(&values)
                    .all(|((_, f), v)| o.get(&f.name) == *v)
            });
            if !taken {
                continue;
            }
            let said = |v: &Option<&String>| v.map_or("boş".to_owned(), |s| format!("“{s}”"));
            let (first, field) = fields[0];
            let message = if fields.len() == 1 {
                format!(
                    "“{}” tabloda tekil olmalı; {} başka bir kayıtta var.",
                    field.label(),
                    said(&values[0])
                )
            } else {
                format!(
                    "{} tabloda birlikte tekil olmalı; ({}) başka bir kayıtta var.",
                    fields
                        .iter()
                        .map(|(_, f)| format!("“{}”", f.label()))
                        .collect::<Vec<_>>()
                        .join(", "),
                    values.iter().map(said).collect::<Vec<_>>().join(", ")
                )
            };
            issues.push(issue(
                codes::UNIQUE,
                FormSeverity::Error,
                self.item_of(first),
                Some(field.key()),
                Some("table/unique"),
                message,
            ));
        }
        issues
    }

    pub(super) fn field_unique_issues(
        &self,
        attrs: &Attrs,
        object: &Object,
        others: &[&Attrs],
    ) -> Vec<FormIssue> {
        let states = self.flags(attrs, object);
        let wanted: Vec<(usize, &Bound, String)> = self
            .items
            .iter()
            .zip(&states)
            .enumerate()
            .filter_map(|(at, (node, state))| {
                let b = node.field.as_ref()?;
                let v = attrs.get(&self.fields[b.index].name)?;
                let unique = b.item.unique || self.fields[b.index].unique;
                (unique && state.shown && !trim_white(v).is_empty()).then(|| (at, b, v.clone()))
            })
            .collect();
        if wanted.is_empty() {
            return Vec::new();
        }
        let mut taken = vec![false; wanted.len()];
        for other in others {
            for (k, (_, b, v)) in wanted.iter().enumerate() {
                if other.get(&self.fields[b.index].name) == Some(v) {
                    taken[k] = true;
                }
            }
        }
        wanted
            .iter()
            .zip(taken)
            .filter(|(_, t)| *t)
            .map(|((at, b, v), _)| {
                let field = &self.fields[b.index];
                let label = b.item.label.as_deref().unwrap_or(field.label());
                issue(
                    codes::UNIQUE,
                    FormSeverity::Error,
                    Some(&self.items[*at].id),
                    Some(field.key()),
                    Some("unique"),
                    format!("“{label}” katmanda tekil olmalı; “{v}” başka bir nesnede var."),
                )
            })
            .collect()
    }
}
