//! Where each project was last looked at on this device: its view when it was left or saved, by its place (a file's
//! path, a cloud project's id), so a project opened again comes back where it was. Its start view alone is not enough:
//! a CBS project of data layers has no objects of its own to fit, and a start view made before its coordinate system
//! was chosen lies at the system's origin. History the program keeps beside Son dosyalar (`son-gorunumler.json` in the
//! same folder), not a setting and not the drawing: the project file does not change for it. The file is written
//! whole and renamed into place; an unreadable one is an empty list.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Projects remembered.
const MAX: usize = 50;
const FORMAT: &str = "kentos.last-views";
const FILE: &str = "son-gorunumler.json";

/// A project's view as it was left: the world point in its middle, the width and height it showed (the project's
/// units) and its turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub place: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub twist: f64,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    format: String,
    version: u32,
    views: Vec<Kept>,
}

/// The views and where they are kept; in memory only without a folder (tests).
#[derive(Debug, Default)]
pub struct LastViews {
    folder: Option<PathBuf>,
    list: Vec<Kept>,
}

impl LastViews {
    pub fn memory() -> Self {
        Self::default()
    }

    /// The views kept in `folder`.
    pub fn open(folder: &Path) -> Self {
        let list = std::fs::read_to_string(folder.join(FILE))
            .ok()
            .and_then(|text| serde_json::from_str::<Stored>(&text).ok())
            .filter(|s| s.format == FORMAT && s.version == 1)
            .map(|s| s.views)
            .unwrap_or_default();
        Self {
            folder: Some(folder.to_path_buf()),
            list,
        }
    }

    /// The view `place` was left on.
    pub fn of(&self, place: &str) -> Option<&Kept> {
        self.list.iter().find(|k| k.place == place)
    }

    /// Keeps `view` for its place, the newest first; one that is not a view (empty, not finite) is not kept.
    pub fn keep(&mut self, view: Kept) {
        let sound = [view.x, view.y, view.width, view.height, view.twist]
            .iter()
            .all(|v| v.is_finite())
            && view.width > 0.0
            && view.height > 0.0;
        if !sound || self.of(&view.place) == Some(&view) {
            return;
        }
        self.list.retain(|k| k.place != view.place);
        self.list.insert(0, view);
        self.list.truncate(MAX);
        self.write();
    }

    /// Writes the list whole, then renames it into place; a failure only loses the convenience.
    fn write(&self) {
        let Some(folder) = &self.folder else { return };
        let stored = Stored {
            format: FORMAT.to_owned(),
            version: 1,
            views: self.list.clone(),
        };
        let Ok(text) = serde_json::to_string_pretty(&stored) else {
            return;
        };
        if std::fs::create_dir_all(folder).is_err() {
            return;
        }
        let temp = folder.join(format!("{FILE}.yaziliyor"));
        if std::fs::write(&temp, text).is_ok() {
            let _ = std::fs::rename(&temp, folder.join(FILE));
        }
    }
}

/// A drawing's place for its view: its file's path, its cloud project; none for one never saved.
pub(crate) fn place_of(doc: &crate::document::Document) -> Option<String> {
    if let Some(c) = doc.cloud_source() {
        return Some(format!("bulut:{}/{}", c.tenant, c.project));
    }
    doc.path.as_ref().map(|p| format!("dosya:{}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(place: &str, x: f64) -> Kept {
        Kept {
            place: place.to_owned(),
            x,
            y: 4_420_000.0,
            width: 800.0,
            height: 600.0,
            twist: 0.0,
        }
    }

    #[test]
    fn a_projects_view_is_kept_across_openings_newest_first_and_bounded() {
        let dir = std::env::temp_dir().join(format!("kentos-son-gorunum-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut views = LastViews::open(&dir);
        for i in 0..(MAX + 3) {
            views.keep(view(&format!("dosya:/p/{i}.kcad"), i as f64));
        }
        views.keep(view("dosya:/p/7.kcad", 486_500.0));
        let again = LastViews::open(&dir);
        assert_eq!(again.list.len(), MAX);
        assert_eq!(again.list[0].place, "dosya:/p/7.kcad");
        assert_eq!(again.of("dosya:/p/7.kcad").map(|k| k.x), Some(486_500.0));
        assert!(again.of("dosya:/p/0.kcad").is_none(), "the oldest went");
        // Not a view: not kept.
        let mut views = again;
        views.keep(Kept {
            width: 0.0,
            ..view("dosya:/p/bos.kcad", 1.0)
        });
        views.keep(Kept {
            x: f64::NAN,
            ..view("dosya:/p/nan.kcad", 1.0)
        });
        assert!(views.of("dosya:/p/bos.kcad").is_none() && views.of("dosya:/p/nan.kcad").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
