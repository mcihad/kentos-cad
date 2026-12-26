//! Schema 40 (docs/specs/kcad-v2.md §6.6, docs/adr/0225): an object's `attachments`, read field by field and checked
//! whole by the contract's rule (`attachments_problem`), as the writers check them. An empty list is not written
//! (canonical bytes).

use kentos_contracts::{Attachment, attachments_problem};

use super::{list, map, text, unknown};
use crate::cbor::Reader;
use crate::error::{Code, KcadError};

pub(super) fn attachments(r: &mut Reader<'_>) -> Result<Vec<Attachment>, KcadError> {
    let at = r.position();
    let out = list(r, |r, _| {
        let mut a = Attachment::default();
        let mut name = None;
        map(r, |r, k| {
            match k {
                "url" => a.url = Some(text(r)?),
                "file" => a.file = Some(text(r)?),
                "name" => name = Some(text(r)?),
                "note" => a.note = Some(text(r)?),
                "asset" => a.asset = Some(text(r)?),
                _ => return Err(unknown(r)),
            }
            Ok(())
        })?;
        a.name = super::required(r, name, "name")?;
        Ok(a)
    })?;
    if out.is_empty() {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "nesnenin ek listesi boş; boş liste yazılmaz",
        ));
    }
    match attachments_problem(&out) {
        Some(problem) => Err(r.fail_at(Code::BadValue, at, &problem)),
        None => Ok(out),
    }
}
