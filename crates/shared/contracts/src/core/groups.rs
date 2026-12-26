//! Object groups (docs/adr/9508 §5): objects selected together, kept by their persistent ids, a DXF or DWG GROUP
//! object each. A group is no object: it is not drawn, has no layer, and its objects stay what they are. A member
//! deleted from the drawing stays in the list and counts for nothing until an undo brings it back; the file is written
//! with the members the drawing has.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// The groups a drawing keeps at most.
pub const MAX_GROUPS: usize = 65_536;
/// The longest name of a group, characters (a DXF name's).
pub const MAX_GROUP_NAME: usize = 255;
/// The longest description, characters.
pub const MAX_GROUP_DESCRIPTION: usize = 255;

/// A group of objects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ObjectGroup {
    /// Its name, unique in the drawing whatever the letters' case, 1 to 255 characters without white space around.
    /// `*A` and a number (`*A1`) is a group made without a name.
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether picking one of its objects picks the group; absent: it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selectable: Option<bool>,
    /// Its objects' persistent ids in the group's order, each once, at least one.
    pub members: Vec<String>,
}

impl ObjectGroup {
    /// Whether picking one of its objects picks the group.
    pub fn selectable(&self) -> bool {
        self.selectable.unwrap_or(true)
    }

    /// Whether it was made without a name (`*A1`).
    pub fn unnamed(&self) -> bool {
        unnamed_group(&self.name)
    }
}

/// Whether `name` is that of a group made without one: `*A` and a number.
pub fn unnamed_group(name: &str) -> bool {
    name.strip_prefix("*A")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether two group names are one (letters' case aside, Turkish I as Turkish).
pub fn same_group_name(a: &str, b: &str) -> bool {
    crate::blocks::name_key(a) == crate::blocks::name_key(b)
}

/// The name of the next group made without one: `*A` and the first number no group of `groups` has.
pub fn next_unnamed_group(groups: &[ObjectGroup]) -> String {
    let taken: HashSet<&str> = groups.iter().map(|g| g.name.as_str()).collect();
    (1u64..)
        .map(|n| format!("*A{n}"))
        .find(|n| !taken.contains(n.as_str()))
        .unwrap_or_default()
}

/// What is wrong with a group's name, or none.
pub fn group_name_problem(name: &str) -> Option<&'static str> {
    if name.trim().is_empty() {
        return Some("grubun adı boş");
    }
    if name.trim() != name {
        return Some("grubun adının başında ya da sonunda boşluk var");
    }
    if name.chars().count() > MAX_GROUP_NAME {
        return Some("grubun adı 255 karakterden uzun");
    }
    if name.starts_with('*') && !unnamed_group(name) {
        return Some("grubun adı * ile başlayamaz");
    }
    if name.chars().any(char::is_control) {
        return Some("grubun adında satır sonu ya da denetim karakteri var");
    }
    None
}

/// What is wrong with a drawing's groups, if anything: too many, a name no group has or twice, a description too long,
/// a group without objects, an id that is none or in one group twice.
pub fn groups_problem(groups: &[ObjectGroup]) -> Option<String> {
    if groups.len() > MAX_GROUPS {
        return Some(format!(
            "{} grup var; bir çizimde en çok {MAX_GROUPS} grup olur",
            groups.len()
        ));
    }
    let mut names = HashSet::new();
    for (i, g) in groups.iter().enumerate() {
        let n = i + 1;
        if let Some(why) = group_name_problem(&g.name) {
            return Some(format!("{n}. grup: {why}"));
        }
        if !names.insert(crate::blocks::name_key(&g.name)) {
            return Some(format!("“{}” adı iki grupta var", g.name));
        }
        if g.description.as_ref().is_some_and(|d| {
            d.is_empty()
                || d.chars().count() > MAX_GROUP_DESCRIPTION
                || d.chars().any(char::is_control)
        }) {
            return Some(format!(
                "“{}” grubunun açıklaması boş, 255 karakterden uzun ya da birden çok satır",
                g.name
            ));
        }
        if g.members.is_empty() {
            return Some(format!("“{}” grubunda nesne yok", g.name));
        }
        let mut seen = HashSet::new();
        for m in &g.members {
            if crate::EntityId::parse(m).is_none_or(|id| id.to_text() != *m) {
                return Some(format!("“{}” grubunda “{m}” nesne kimliği değil", g.name));
            }
            if !seen.insert(m.as_str()) {
                return Some(format!("“{}” grubunda bir nesne iki kez var", g.name));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(name: &str, members: &[&str]) -> ObjectGroup {
        ObjectGroup {
            name: name.into(),
            description: None,
            selectable: None,
            members: members.iter().map(|m| (*m).to_owned()).collect(),
        }
    }

    const A: &str = "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f";

    #[test]
    fn names_are_one_whatever_the_case_and_the_star_is_the_unnamed_groups() {
        assert!(groups_problem(&[group("Salon", &[A]), group("*A1", &[A])]).is_none());
        assert!(groups_problem(&[group("Salon", &[A]), group("SALON", &[A])]).is_some());
        assert!(groups_problem(&[group("*B1", &[A])]).is_some());
        assert!(groups_problem(&[group(" Salon", &[A])]).is_some());
        assert_eq!(next_unnamed_group(&[]), "*A1");
        assert_eq!(
            next_unnamed_group(&[group("*A1", &[A]), group("*A3", &[A])]),
            "*A2"
        );
    }

    #[test]
    fn a_group_holds_each_object_once_and_at_least_one() {
        assert!(groups_problem(&[group("a", &[])]).is_some());
        assert!(groups_problem(&[group("a", &[A, A])]).is_some());
        assert!(groups_problem(&[group("a", &["12"])]).is_some());
    }
}
