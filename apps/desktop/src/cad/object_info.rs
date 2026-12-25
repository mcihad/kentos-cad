//! What Bilgi's card says of an object (docs/adr/0225 §5): its kind and label, its layer, its values; and a linked
//! document opened in the system's opener.

use kentos_domain::Slot;

use crate::app::App;
use crate::selecting::kind_title;

/// An object's card: its title, the line under it (its layer and which record it is) and its rows (an attribute's name
/// and value).
#[derive(Clone, Debug, Default)]
pub struct ObjectCard {
    pub title: String,
    pub about: String,
    pub rows: Vec<(String, String)>,
}

/// How a value never written shows (docs/adr/9188).
pub(crate) const NULL: &str = "NULL";

/// A code of a value list by its label (docs/adr/9188, 9194).
fn shown_value(field: Option<&kentos_commands::LayerField>, raw: String) -> String {
    match field {
        Some(f) if f.values.as_ref().is_some_and(|v| !v.is_empty()) && !raw.is_empty() => {
            kentos_commands::display_value(f, &raw)
        }
        _ => raw,
    }
}

impl App {
    /// A linked document or picture opened in the system's opener; a file of
    /// another kind is not (docs/adr/0225 §4: no program is run).
    pub(crate) fn open_document(&mut self, name: &str, file: &str) {
        let folder = self
            .document
            .as_ref()
            .and_then(|d| d.path.as_deref())
            .and_then(std::path::Path::parent);
        let path = crate::pictures::resolve(file, folder);
        if !opens(&path) {
            self.warn(format!(
                "“{name}” açılmadı: “{}” bir belge ya da resim değil (PDF, TXT, CSV, JPEG, PNG, TIFF, DOC, XLS, ODT, ODS, DWG, DXF açılır).",
                path.display()
            ));
            return;
        }
        if !path.exists() {
            self.warn(format!("“{name}” bulunamadı: {}.", path.display()));
            return;
        }
        if let Err(e) = crate::sheet_pdf::open_with_viewer(&path) {
            self.warn(format!("“{name}” açılamadı: {e}."));
        }
    }

    /// The card of the object in `slot`: its layer's declared fields in their order, then its other attributes; a field
    /// never written says NULL, an empty text shows empty (docs/adr/9188).
    pub(crate) fn slot_card(&self, slot: Slot) -> Option<ObjectCard> {
        let doc = self.document.as_ref()?;
        let e = doc.model.get(slot)?;
        let base = e.base();
        let kind = kind_title(e.kind());
        let title = match &base.label {
            Some(label) => format!("{kind} {label}"),
            None => kind.to_owned(),
        };
        let layer = doc.model.layers().get(&base.layer_id);
        let declared: Vec<&kentos_commands::LayerField> =
            layer.map(|n| n.fields.iter().collect()).unwrap_or_default();
        let mut rows: Vec<(String, String)> = declared
            .iter()
            .map(|f| {
                let v = match base.attrs.get(&f.name) {
                    Some(raw) => shown_value(Some(f), raw.clone()),
                    None => NULL.to_owned(),
                };
                (f.name.clone(), v)
            })
            .collect();
        rows.extend(
            base.attrs
                .iter()
                .filter(|(k, _)| !declared.iter().any(|f| f.name == **k))
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        // Two layers' objects under one click are told apart by the layer and the object's lasting id (docs/adr/9145):
        // the id's last eight digits, its first being the time it was made, the same for objects made together.
        let id = doc.model.uid(slot)?.to_string();
        Some(ObjectCard {
            title,
            about: format!(
                "{} katmanı · kimlik …{}",
                self.layer_name(&base.layer_id),
                &id[id.len().saturating_sub(8)..]
            ),
            rows,
        })
    }
}

/// The files an attachment opens: documents and pictures by their extension.
pub(crate) fn opens(path: &std::path::Path) -> bool {
    const KINDS: [&str; 16] = [
        "pdf", "txt", "csv", "jpg", "jpeg", "png", "tif", "tiff", "doc", "docx", "xls", "xlsx",
        "odt", "ods", "dwg", "dxf",
    ];
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| KINDS.contains(&e.to_ascii_lowercase().as_str()))
}
