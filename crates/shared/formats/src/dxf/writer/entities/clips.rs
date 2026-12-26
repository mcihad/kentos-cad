//! An insert's clipping as a SPATIAL_FILTER (docs/adr/9502; entities.rs's Writer).

use super::*;
use crate::dxf::clips::{Kept, outside};

/// The filters an insert is written with.
pub(super) struct Clipped {
    /// What the first insert shows.
    pub ring: Vec<Vec2>,
    /// What the second shows, when the clipping keeps the outside.
    pub other: Option<Vec<Vec2>>,
    /// The clipping itself, as its KentOS data.
    pub kept: Option<String>,
}

impl Writer<'_> {
    /// How `i`'s clipping is written, its block drawing within `extent`; none for an insert that is not clipped, or
    /// whose block draws nothing.
    pub(super) fn clipping(
        &mut self,
        i: &InsertEntity,
        extent: Option<&Bounds>,
    ) -> Option<Clipped> {
        const WHAT: &str = "Kırpma";
        let clip = i.clipping.as_ref()?;
        if let Some(why) = clip.problem() {
            self.report
                .note(WHAT, &format!("yazılmadı, blok bütün yazıldı: {why}"), 0);
            return None;
        }
        self.attached.clip(clip.frame);
        let halves = if clip.inverted {
            let found = extent.and_then(|b| outside(&clip.boundary, b));
            if found.is_none() {
                self.report.note(
                    WHAT,
                    "dışı gösteren kırpma yazılmadı: bloğun çizdiği bir şey yok ya da sınırı bilinmiyor",
                    0,
                );
                return None;
            }
            self.report.note(
                WHAT,
                "dışı gösteren kırpma, bloğun sınırın üstünü ve altını gösteren iki yerleştirmesi olarak yazıldı (DXF'in kırpması yalnız içi gösterir); KentOS tek yerleştirme olarak geri okur",
                0,
            );
            found
        } else {
            None
        };
        let kept = Kept {
            clip: clip.clone(),
            extent: extent.copied().filter(|_| clip.inverted),
        };
        let (ring, other) = match halves {
            Some([above, below]) => (above, Some(below)),
            None => (clip.boundary.clone(), None),
        };
        Some(Clipped {
            ring,
            other,
            kept: serde_json::to_string(&kept).ok(),
        })
    }
}
