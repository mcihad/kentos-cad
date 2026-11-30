//! What a relation's child holds of its parent (docs/adr/0405 §1, 0409 §1, 9135): its persistent id, or the value of
//! the relation's parent key field; a many-to-many child holds several, joined by `;`. The desktop's document follows a
//! deleted parent's children by this rule, the server judges a commit that deletes one by it (docs/adr/0768).

use crate::record::Attrs;
use kentos_contracts::trim_white;

/// Whether a child's field value `value` holds the parent code `code`.
pub fn holds_code(value: &str, code: &str) -> bool {
    value.split(';').any(|h| trim_white(h) == code)
}

/// What the parent `uid` with `attrs` gives its children to hold: the value of its key field named `key` (the spaces
/// round it dropped; none when empty), else its persistent id.
pub fn parent_code(key: Option<&str>, uid: &str, attrs: &Attrs) -> Option<String> {
    crate::lookup::code_of(key, attrs, Some(uid)).map(str::to_owned)
}
