//! Schema 40 (docs/specs/kcad-v2.md §6.6, docs/adr/0225): an object's `attachments`, checked by the contract's rule as
//! the readers check them, their keys sorted as RFC 8949 sorts them.

use kentos_contracts::{Attachment, attachments_problem};

use super::Encoder;
use crate::cbor::Seg;
use crate::error::{Code, KcadError};

impl<'d> Encoder<'d> {
    /// An object's attachments, in their order.
    pub(super) fn attachments(&mut self, list: &'d [Attachment]) -> Result<(), KcadError> {
        if let Some(problem) = attachments_problem(list) {
            return Err(self.fail(Code::BadValue, &problem));
        }
        self.open(list.len(), false)?;
        for (i, a) in list.iter().enumerate() {
            self.at(Seg::Index(i), |e| {
                let n = 1 + [&a.url, &a.file, &a.note, &a.asset]
                    .iter()
                    .filter(|v| v.is_some())
                    .count();
                e.open(n, true)?;
                // url (3), file name note (4), asset (5).
                if let Some(url) = &a.url {
                    e.key("url");
                    e.at(Seg::Name("url"), |e| e.text(url))?;
                }
                if let Some(file) = &a.file {
                    e.key("file");
                    e.at(Seg::Name("file"), |e| e.text(file))?;
                }
                e.key("name");
                e.at(Seg::Name("name"), |e| e.text(&a.name))?;
                if let Some(note) = &a.note {
                    e.key("note");
                    e.at(Seg::Name("note"), |e| e.text(note))?;
                }
                if let Some(asset) = &a.asset {
                    e.key("asset");
                    e.at(Seg::Name("asset"), |e| e.text(asset))?;
                }
                e.close();
                Ok(())
            })?;
        }
        self.close();
        Ok(())
    }
}
