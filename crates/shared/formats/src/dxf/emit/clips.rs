//! An insert's clipping read from its SPATIAL_FILTER (docs/adr/9502; emit.rs's Emitter).

use super::super::clips::{IDENTITY, Kept};
use super::*;
use kentos_contracts::InsertClip;

const WHAT: &str = "Kırpma";

impl Emitter<'_> {
    /// Whether an insert is the second half of a clipping KentOS wrote with two (it keeps the outside): the first has
    /// it whole.
    pub(super) fn is_clip_rest(&mut self, e: &Parsed, name: &str) -> bool {
        let Some(filter) = e.dictionary.and_then(|d| self.filters.get(&d)) else {
            return false;
        };
        if !e.meta.as_ref().is_some_and(|m| m.arm) {
            return false;
        }
        let at = self
            .clip_rest
            .iter()
            .position(|(n, ring)| n == name && *ring == filter.ring);
        at.map(|k| self.clip_rest.remove(k)).is_some()
    }

    /// The clipping of an insert of the block `name`: the one KentOS wrote while the file's boundary is still its own,
    /// else the file's; none, said, for one KentOS cannot hold.
    pub(super) fn clip_of(&mut self, e: &Parsed, name: &str) -> Option<InsertClip> {
        let filter = self.filters.get(&e.dictionary?)?.clone();
        if !filter.on {
            self.note(WHAT, "kapalı kırpma alınmadı; blok bütün görünür", e.line);
            return None;
        }
        let own = e
            .meta
            .as_ref()
            .and_then(|m| m.clip.as_deref())
            .and_then(|json| serde_json::from_str::<Kept>(json).ok())
            .filter(|_| !filter.depth && filter.to_block == IDENTITY && filter.to_plane == IDENTITY)
            .and_then(|k| k.rings().map(|r| (k.clip, r)))
            .filter(|(clip, (ring, _))| *ring == filter.ring && clip.problem().is_none());
        if let Some((clip, (_, rest))) = own {
            self.clip_rest
                .extend(rest.map(|ring| (name.to_owned(), ring)));
            return Some(clip);
        }
        let made = filter.boundary().and_then(|boundary| {
            let clip = InsertClip {
                boundary,
                inverted: false,
                frame: self.clip_frame,
            };
            match clip.problem() {
                None => Ok(clip),
                Some(_) => Err("kırpma sınırının alanı yok"),
            }
        });
        match made {
            Ok(clip) => Some(clip),
            Err(why) => {
                self.note(
                    WHAT,
                    &format!("{why}; alınmadı, blok bütün görünür"),
                    e.line,
                );
                None
            }
        }
    }

    /// An insert opened into its objects has no clipping: said.
    pub(super) fn clip_lost(&mut self, e: &Parsed, clip: Option<InsertClip>) {
        if clip.is_some() {
            self.note(
                WHAT,
                "patlatılarak alınan bloğun kırpması uygulanmadı; içeriği bütün alındı",
                e.line,
            );
        }
    }
}
