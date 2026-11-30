//! Every field hidden (veil.rs, docs/adr/8057 §103, PY-AI-13): the veil of an agent the user or the organisation sends
//! no attribute value, and how a free text hides a value there.

use std::collections::BTreeSet;

use kentos_domain::Document;
use kentos_native_application::python_call::redacted_names;

use super::Veil;

/// The keys whose texts say what an answer's parts are, not what the drawing holds: a free text's words are not
/// hidden there ([`Veil::everything`]), only a quoted value.
pub const STRUCTURAL: [&str; 14] = [
    "id", "uid", "uids", "layerId", "kind", "type", "command", "code", "field", "fields", "path",
    "rule", "version", "revision",
];

/// What a drawing's summary says to an agent sent no attribute value (`valuesWithheld`).
pub const WITHHELD: &str = "Bu ajana öznitelik değerleri gönderilmiyor: kullanıcının ya da kurumun seçimi (Uygulama \
                            ayarları › Yapay zekâ › ajan › Gönderilen veri). Değerleri ekranda kullanıcı görür.";

impl Veil {
    /// Every field of `doc` hidden from an agent and every value they hold (docs/adr/8057 §103, PY-AI-13: the user's
    /// or the organisation's choice that no attribute value goes to an AI service): the names its objects' attributes
    /// use and those its forms and layers hide. None when the drawing has no attribute at all.
    pub fn everything(doc: &Document) -> Option<Veil> {
        let mut names: BTreeSet<String> = redacted_names(doc).into_iter().collect();
        let mut values = BTreeSet::new();
        for e in doc.entities() {
            for (k, v) in &e.base().attrs {
                names.insert(k.clone());
                if !v.is_empty() {
                    values.insert(v.clone());
                }
            }
        }
        if names.is_empty() {
            return None;
        }
        Some(Veil {
            names: names.into_iter().collect(),
            values,
            everything: true,
        })
    }

    /// The veil an agent reads `doc` through: every field when `everything`, else the fields the drawing hides.
    pub fn for_agent(doc: &Document, everything: bool) -> Option<Veil> {
        if everything {
            Veil::everything(doc)
        } else {
            Veil::of(doc)
        }
    }

    /// [`Veil::new`] hiding every field ([`Veil::everything`]): tests and other hosts.
    pub fn new_everything(names: Vec<String>, values: impl IntoIterator<Item = String>) -> Veil {
        Veil {
            everything: true,
            ..Veil::new(names, values)
        }
    }

    /// Whether every field is hidden.
    pub fn hides_everything(&self) -> bool {
        self.everything
    }

    /// A text with every hidden value it holds as whole words written as hidden (`kentos_domain::hide_words`).
    pub(super) fn words(&self, text: &str) -> String {
        kentos_domain::hide_words(text, &self.values)
    }
}
