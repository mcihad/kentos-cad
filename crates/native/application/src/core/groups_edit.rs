//! `cad.groups.edit` v1 (docs/adr/9508 §5): Grupla, Grubu çöz and Grubu düzenle. The drawing's groups are its own list
//! beside the objects ([`kentos_commands::ObjectGroup`]), changed as one undo step. The shared cases are
//! `fixtures/commands/v1/cad.groups.edit.json`.

use std::collections::HashSet;

use kentos_commands::groups::{
    MAX_GROUP_DESCRIPTION, group_name_problem, next_unnamed_group, same_group_name,
};
use kentos_commands::{CommandResult, GroupsAction, GroupsEdit, GroupsEdited, ObjectGroup};
use kentos_domain::Document;

use crate::ExecutionContext;
use crate::checks::{self, Stop, fail};
use crate::codes;

/// The undo steps' names.
pub const GROUP_STEP: &str = "Grupla";
pub const CHANGE_STEP: &str = "Grubu düzenle";
pub const DISSOLVE_STEP: &str = "Grubu çöz";

/// The groups as an action leaves them.
struct Next {
    groups: Vec<ObjectGroup>,
    changed: Vec<String>,
    label: &'static str,
}

fn named(name: &str) -> Result<(), Stop> {
    match group_name_problem(name) {
        Some(why) => Err(fail(
            codes::INVALID_GROUP,
            format!("Grup yapılmadı: {why}."),
            "action.name",
        )),
        None => Ok(()),
    }
}

fn described(text: Option<&String>) -> Result<(), Stop> {
    let bad =
        |d: &String| d.chars().count() > MAX_GROUP_DESCRIPTION || d.chars().any(char::is_control);
    if text.is_some_and(bad) {
        return Err(fail(
            codes::INVALID_GROUP,
            "Grubun açıklaması 255 karakterden uzun ya da birden çok satır; tek satırda kısaltın."
                .into(),
            "action.description",
        ));
    }
    Ok(())
}

/// The input wrong by itself, whatever the drawing holds.
fn written(action: &GroupsAction) -> Result<(), Stop> {
    match action {
        GroupsAction::Create {
            uids,
            name,
            description,
        } => {
            checks::uids(uids, "Gruplanacak nesne verilmedi.")?;
            name.as_deref().map_or(Ok(()), named)?;
            described(description.as_ref())
        }
        GroupsAction::Change {
            name,
            description,
            add,
            remove,
            ..
        } => {
            for list in [add, remove] {
                if !list.is_empty() {
                    checks::uids(list, "")?;
                }
            }
            name.as_deref().map_or(Ok(()), named)?;
            described(description.as_ref())
        }
        GroupsAction::Dissolve { groups, uids } => {
            if groups.is_empty() || !uids.is_empty() {
                checks::uids(uids, "Çözülecek grup ya da nesnesi verilmedi.")?;
            }
            Ok(())
        }
        GroupsAction::Query => Ok(()),
    }
}

fn found(groups: &[ObjectGroup], name: &str) -> Result<usize, Stop> {
    groups
        .iter()
        .position(|g| same_group_name(&g.name, name))
        .ok_or_else(|| {
            fail(
                codes::GROUP_NOT_FOUND,
                format!("“{name}” adlı grup çizimde yok. Grupların adını listeden alın."),
                "action.group",
            )
        })
}

/// No other group than the one at `own` has the name.
fn free(groups: &[ObjectGroup], name: &str, own: Option<usize>) -> Result<(), Stop> {
    let taken = groups
        .iter()
        .enumerate()
        .any(|(i, g)| Some(i) != own && same_group_name(&g.name, name));
    if taken {
        return Err(fail(
            codes::GROUP_EXISTS,
            format!("“{name}” adlı bir grup zaten var. Başka bir ad verin ya da önce onu çözün."),
            "action.name",
        ));
    }
    Ok(())
}

/// The ids of `uids`, each once, every one an object of the drawing.
fn members(doc: &Document, uids: &[String]) -> Result<Vec<String>, Stop> {
    Ok(checks::named(doc, uids)?
        .into_iter()
        .map(|(_, _, _, uid)| uid.clone())
        .collect())
}

fn check(doc: &Document, input: &GroupsEdit) -> Result<Next, Stop> {
    written(&input.action)?;
    checks::revision(doc, input.expected_revision.as_deref())?;
    let mut groups = doc.groups().to_vec();
    let mut changed = Vec::new();
    let label = match &input.action {
        GroupsAction::Create {
            uids,
            name,
            description,
        } => {
            let members = members(doc, uids)?;
            let name = match name {
                Some(name) => {
                    free(&groups, name, None)?;
                    name.clone()
                }
                None => next_unnamed_group(&groups),
            };
            changed.push(name.clone());
            groups.push(ObjectGroup {
                name,
                description: description.clone().filter(|d| !d.is_empty()),
                selectable: None,
                members,
            });
            GROUP_STEP
        }
        GroupsAction::Change {
            group,
            name,
            description,
            selectable,
            add,
            remove,
        } => {
            let add = members(doc, add)?;
            let at = found(&groups, group)?;
            if let Some(name) = name {
                free(&groups, name, Some(at))?;
            }
            let before = groups[at].clone();
            let g = &mut groups[at];
            if let Some(name) = name {
                g.name.clone_from(name);
            }
            if let Some(d) = description {
                g.description = Some(d.clone()).filter(|d| !d.is_empty());
            }
            if let Some(on) = selectable {
                g.selectable = (!on).then_some(false);
            }
            let leaving: HashSet<&String> = remove.iter().collect();
            g.members.retain(|m| !leaving.contains(m));
            for uid in add {
                if !g.members.contains(&uid) {
                    g.members.push(uid);
                }
            }
            if *g != before {
                changed.push(g.name.clone());
            }
            if !held(doc, &groups[at]) {
                groups.remove(at);
            }
            CHANGE_STEP
        }
        GroupsAction::Dissolve {
            groups: names,
            uids,
        } => {
            let uids: HashSet<String> = members(doc, uids)?.into_iter().collect();
            let mut going = HashSet::new();
            for name in names {
                going.insert(found(&groups, name)?);
            }
            for (i, g) in groups.iter().enumerate() {
                if g.members.iter().any(|m| uids.contains(m)) {
                    going.insert(i);
                }
            }
            if going.is_empty() {
                return Err(fail(
                    codes::NOT_GROUPED,
                    "Seçilen nesnelerin hiçbiri bir grupta değil; çözülecek grup yok.".into(),
                    "action.uids",
                ));
            }
            let mut i = 0;
            groups.retain(|g| {
                let goes = going.contains(&i);
                i += 1;
                if goes {
                    changed.push(g.name.clone());
                }
                !goes
            });
            DISSOLVE_STEP
        }
        GroupsAction::Query => "",
    };
    Ok(Next {
        groups,
        changed,
        label,
    })
}

/// Whether the drawing has an object of the group.
fn held(doc: &Document, g: &ObjectGroup) -> bool {
    g.members.iter().any(|m| doc.object_of(m).is_some())
}

fn answer(doc: &Document, next: &Next) -> GroupsEdited {
    GroupsEdited {
        changed: next.changed.clone(),
        groups: present(doc, &next.groups),
        revision: doc.revision().to_string(),
    }
}

/// The groups with the objects the drawing has; one with none left out. What a file is written with.
pub fn present(doc: &Document, groups: &[ObjectGroup]) -> Vec<ObjectGroup> {
    groups
        .iter()
        .filter_map(|g| {
            let members: Vec<String> = g
                .members
                .iter()
                .filter(|m| doc.object_of(m).is_some())
                .cloned()
                .collect();
            (!members.is_empty()).then(|| ObjectGroup {
                members,
                ..g.clone()
            })
        })
        .collect()
}

pub fn validate(cx: &ExecutionContext<'_>, input: &GroupsEdit) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// The groups as they would be, nothing written.
pub fn plan(cx: &ExecutionContext<'_>, input: &GroupsEdit) -> CommandResult<GroupsEdited> {
    match check(cx.doc, input) {
        Ok(next) => CommandResult::Completed {
            output: answer(cx.doc, &next),
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}

pub fn execute(cx: &mut ExecutionContext<'_>, input: GroupsEdit) -> CommandResult<GroupsEdited> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_GROUPS_EDIT,
        kentos_commands::CAD_GROUPS_EDIT_VERSION,
        input,
        |cx, input| {
            let next = match check(cx.doc, &input) {
                Ok(next) => next,
                Err(stop) => return stop.into(),
            };
            if !matches!(input.action, GroupsAction::Query) {
                cx.doc.set_groups_in_step(next.groups.clone(), next.label);
            }
            CommandResult::Completed {
                output: answer(cx.doc, &next),
                warnings: Vec::new(),
            }
        },
    )
}
