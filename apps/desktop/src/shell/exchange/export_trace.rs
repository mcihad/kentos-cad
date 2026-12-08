//! What a usage trace does in the export windows that share the scope and the layers' table (GeoJSON, KML/KMZ, GPX;
//! plan/bakim.md BK-102): the scope picked by its words, with or without its count (“Seçili” or “Seçili (3)”), a
//! layer's box by the layer's path as the table shows it, “Bütün katmanlar” for every one. A box already so sends
//! nothing, as a click on it would change it.

use std::collections::BTreeSet;

use super::dxf_export::Scope;
use crate::app::App;

/// The scope's field.
pub(super) const OBJECTS: &str = "Yazılacak nesneler";
/// The primary button.
pub(super) const RUN: &str = "Dışa aktar…";
/// The table's head box.
const EVERY: &str = "Bütün katmanlar";
/// The row of the objects without a layer.
const NO_LAYER: &str = "Katmanı olmayan nesneler";

/// The scope the words name.
pub(super) fn scope_named(item: &str) -> Result<Scope, String> {
    Scope::ALL
        .into_iter()
        .find(|s| item == s.label() || item.starts_with(&format!("{} (", s.label())))
        .ok_or_else(|| format!("{OBJECTS}: “{item}” seçeneği yok"))
}

/// What a layer box's change sends.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Toggle {
    /// The head box: every layer.
    All,
    /// One layer's, by its id.
    One(String),
}

impl App {
    /// The box with `words` set `on` among the layers `ids` (the window's table) with `excluded` left out: what it
    /// sends, none when it is already so. The head box takes every layer in when some are out and every one out when
    /// none is; one that would only take some out is refused (the window has no such click).
    pub(super) fn layer_box(
        &self,
        ids: &[String],
        excluded: &BTreeSet<String>,
        words: &str,
        on: bool,
    ) -> Result<Option<Toggle>, String> {
        if words == EVERY || words.starts_with(&format!("{EVERY} (")) {
            let out = ids.iter().filter(|id| excluded.contains(*id)).count();
            return match (on, out) {
                (true, 0) => Ok(None),
                (true, _) => Ok(Some(Toggle::All)),
                (false, 0) => Ok(Some(Toggle::All)),
                (false, n) if n == ids.len() => Ok(None),
                (false, _) => Err(format!(
                    "“{EVERY}” kutusu bazı katmanlar dışarıdayken önce hepsini alır; katmanları tek tek kapatın"
                )),
            };
        }
        let layers = self.document.as_ref().map(|d| d.model.layers());
        let id = ids
            .iter()
            .find(|id| match layers.and_then(|l| l.get(id)) {
                Some(_) => self.layer_path(id) == words,
                None => words == NO_LAYER,
            })
            .ok_or_else(|| format!("“{words}” katmanı bu kapsamda yok"))?;
        Ok((excluded.contains(id) == on).then(|| Toggle::One(id.clone())))
    }
}
