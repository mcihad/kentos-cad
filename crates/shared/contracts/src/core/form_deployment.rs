//! How a cloud project's published forms are deployed (docs/adr/0884; plan/form.md FORM-ACL-04, FORM-DEC-04 A,
//! FORM-DEC-12): the server's own record beside the project, not the drawing's: who of the Veri girişi uses each
//! form, and whether a sent record's decision needs another person (dört göz). A local drawing has none.
//!
//! `project.forms.deploy` v1 sets it whole (`forms.publish`); `GET …/projects/{project}/forms/deployment` reads it.

use serde::{Deserialize, Serialize};

pub const PROJECT_FORMS_DEPLOY: &str = "project.forms.deploy";
pub const PROJECT_FORMS_DEPLOY_VERSION: u32 = 1;

/// The most forms a deployment names, and the most people one form's audience holds.
pub const MOST_DEPLOYED_FORMS: usize = 100;
pub const MOST_FORM_AUDIENCE: usize = 1_000;

/// A project's form deployment, the input and the answer of `project.forms.deploy`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FormDeployment {
    /// Dört göz: the person whose step sent a record (into a state that is neither the first nor a draft) does not
    /// take its decision (the next step).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub four_eyes: bool,
    /// The forms only some Veri girişi use, each with them; a form not named here is every Veri girişi's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audiences: Vec<FormAudience>,
}

/// The Veri girişi who use one form (docs/adr/0884 §1).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FormAudience {
    /// The form's id.
    pub form: String,
    /// The people's user ids (lowercase UUID texts with hyphens); none: no Veri girişi uses it.
    #[serde(default)]
    pub users: Vec<String>,
}

impl FormDeployment {
    /// Whether the Veri girişi `user` (a user id) uses the form `form`.
    pub fn uses(&self, form: &str, user: &str) -> bool {
        self.audiences
            .iter()
            .find(|a| a.form == form)
            .is_none_or(|a| a.users.iter().any(|u| u == user))
    }

    /// What is wrong with it, by its shape: too many forms or people, a form named twice, a user id that is no UUID.
    pub fn problem(&self) -> Option<String> {
        if self.audiences.len() > MOST_DEPLOYED_FORMS {
            return Some(format!(
                "Dağıtım en çok {MOST_DEPLOYED_FORMS} formun kitlesini tutar; {} verildi.",
                self.audiences.len()
            ));
        }
        for (i, a) in self.audiences.iter().enumerate() {
            if self.audiences[..i].iter().any(|b| b.form == a.form) {
                return Some(format!("“{}” formunun kitlesi iki kez verildi.", a.form));
            }
            if a.users.len() > MOST_FORM_AUDIENCE {
                return Some(format!(
                    "“{}” formunun kitlesi en çok {MOST_FORM_AUDIENCE} kişidir; {} verildi.",
                    a.form,
                    a.users.len()
                ));
            }
            if let Some(u) = a.users.iter().find(|u| !uuid_text(u)) {
                return Some(format!(
                    "“{}” formunun kitlesinde “{u}” bir kullanıcı kimliği değil.",
                    a.form
                ));
            }
        }
        None
    }
}

/// Whether `text` is a UUID as lowercase text with hyphens (8-4-4-4-12 hexadecimal digits).
fn uuid_text(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    parts.len() == 5
        && parts.iter().zip([8, 4, 4, 4, 12]).all(|(p, n)| {
            p.len() == n
                && p.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_not_named_is_everyone_s_and_a_named_one_only_its_people_s() {
        let ali = "0199aaaa-0000-7000-8000-000000000001";
        let d = FormDeployment {
            four_eyes: true,
            audiences: vec![FormAudience {
                form: "hasar".into(),
                users: vec![ali.into()],
            }],
        };
        assert!(d.uses("hasar", ali));
        assert!(!d.uses("hasar", "0199aaaa-0000-7000-8000-000000000002"));
        assert!(d.uses("baska", "0199aaaa-0000-7000-8000-000000000002"));
        assert_eq!(d.problem(), None);
        let twice = FormDeployment {
            audiences: vec![d.audiences[0].clone(), d.audiences[0].clone()],
            ..d.clone()
        };
        assert!(twice.problem().unwrap().contains("iki kez"));
        let wrong = FormDeployment {
            audiences: vec![FormAudience {
                form: "hasar".into(),
                users: vec!["ali".into()],
            }],
            ..d
        };
        assert!(wrong.problem().unwrap().contains("kullanıcı kimliği değil"));
    }
}
