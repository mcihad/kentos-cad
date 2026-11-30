//! What a Veri girişi may write of a record (docs/adr/0764 §1, docs/adr/0766): the fields its layer's live forms
//! show, on a layer a live form writes. A field they do not show it never read: its absence keeps the stored value
//! (it writes what it reads, docs/adr/0411 §6); a value it gives that differs from the stored one is refused, never
//! kept silently. It makes a new record of such a layer the same way (a point, a line, a polyline, a polygon or a
//! record without a shape), and adds or removes the attachments its forms' attachments items accept; it deletes
//! none. The server's guard and the desktop's document ask the same rule.

use kentos_contracts::{Attachment, Entity};

use crate::reach::Reach;
use crate::record::Attrs;

/// Why a Veri girişi may not write a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryRefusal {
    /// No live form writes the layer's records.
    NoForm,
    /// The first field (by name) the change writes that the layer's live forms do not show.
    Hidden(String),
    /// A new object that is no record: its kind in words (“yazı”, “daire” …).
    NotARecord(String),
    /// The first attachment (by its name) the change adds or removes that no attachments item of the layer's live
    /// forms accepts.
    Attachment(String),
}

impl EntryRefusal {
    /// The refusal in words, for the layer named `layer`.
    pub fn message(&self, layer: &str) -> String {
        match self {
            EntryRefusal::NoForm => format!(
                "“{layer}” katmanının yayımlanmış formu yok; Veri girişi bu katmanın kayıtlarını değiştiremez. Katmana bir form yayımlatın ya da proje yöneticisine başvurun."
            ),
            EntryRefusal::Hidden(field) => format!(
                "“{field}” alanı “{layer}” katmanının formlarında yok; Veri girişi onu yazamaz. Alanı formun yayınına ekletin ya da proje yöneticisine başvurun."
            ),
            EntryRefusal::NotARecord(kind) => format!(
                "Veri girişi “{layer}” katmanına {kind} eklemez; yalnız kayıt ekler: nokta, çizgi, çoklu çizgi, çokgen ya da şekilsiz kayıt."
            ),
            EntryRefusal::Attachment(name) => format!(
                "“{name}” eki “{layer}” katmanının formlarının ek öğesinin almadığı türde; Veri girişi onu ekleyemez ya da kaldıramaz. Formun ek öğesine bu türü ekletin ya da proje yöneticisine başvurun."
            ),
        }
    }
}

/// Why `reach`'s Veri girişi may not change a `layer` record's attributes from `before` to `after`;
/// none when it may (or nothing changes).
pub fn entry_write_refusal(
    reach: &Reach,
    layer: &str,
    before: &Attrs,
    after: &Attrs,
) -> Option<EntryRefusal> {
    let hidden = |k: &str| !reach.level(layer, k).readable();
    let changed: Vec<&String> = before
        .keys()
        .chain(after.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter(|k| {
            if hidden(k) {
                after.get(*k).is_some_and(|v| before.get(*k) != Some(v))
            } else {
                before.get(*k) != after.get(*k)
            }
        })
        .collect();
    if changed.is_empty() {
        return None;
    }
    if !reach.through_live_form(layer) {
        return Some(EntryRefusal::NoForm);
    }
    changed
        .into_iter()
        .find(|k| hidden(k))
        .map(|k| EntryRefusal::Hidden(k.clone()))
}

/// The kind of a new object a Veri girişi may not make, in words; none for a record (docs/adr/0766 §1).
pub fn not_a_record(entity: &Entity) -> Option<&'static str> {
    match entity {
        Entity::Point(_)
        | Entity::Line(_)
        | Entity::Polyline(_)
        | Entity::Polygon(_)
        | Entity::Record(_) => None,
        Entity::Text(_) | Entity::Leader(_) | Entity::Table(_) => Some("yazı ya da tablo"),
        Entity::Dimension(_) => Some("ölçü"),
        Entity::Hatch(_) => Some("tarama"),
        Entity::Insert(_) => Some("blok"),
        Entity::Image(_) | Entity::Raster(_) | Entity::PointCloud(_) => Some("resim ya da bulut"),
        Entity::Circle(_) | Entity::Arc(_) | Entity::Ellipse(_) => Some("daire ya da yay"),
        _ => Some("bu türde nesne"),
    }
}

/// Why `reach`'s Veri girişi may not make the new `layer` record `entity` (docs/adr/0766 §1): no live form writes the
/// layer, the object is no record, or it writes a field the forms do not show (by name). None when it may; the
/// server still judges the record with the form and its scope.
pub fn entry_create_refusal(reach: &Reach, layer: &str, entity: &Entity) -> Option<EntryRefusal> {
    if !reach.through_live_form(layer) {
        return Some(EntryRefusal::NoForm);
    }
    if let Some(kind) = not_a_record(entity) {
        return Some(EntryRefusal::NotARecord(kind.to_owned()));
    }
    entry_write_refusal(reach, layer, &Attrs::new(), &entity.base().attrs)
        .or_else(|| entry_attachments_refusal(reach, layer, &[], &entity.base().attachments))
}

/// Why `reach`'s Veri girişi may not change a `layer` record's attachments from `before` to `after` (docs/adr/0766
/// §2): no live form writes the layer, or one added or removed (the added first, in order) is of a kind no
/// attachments item of its live forms accepts. None when it may (or nothing changes).
pub fn entry_attachments_refusal(
    reach: &Reach,
    layer: &str,
    before: &[Attachment],
    after: &[Attachment],
) -> Option<EntryRefusal> {
    if before == after {
        return None;
    }
    if !reach.through_live_form(layer) {
        return Some(EntryRefusal::NoForm);
    }
    let added = after.iter().filter(|a| !before.contains(a));
    let removed = before.iter().filter(|a| !after.contains(a));
    added
        .chain(removed)
        .find(|a| !reach.reads_attachment(layer, a.kind()))
        .map(|a| EntryRefusal::Attachment(a.name.clone()))
}
