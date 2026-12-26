//! An IMAGE as a picture linked to its file and a WIPEOUT as a mask (docs/adr/9502; emit.rs's Emitter).

use super::super::entity::ImageGroups;
use super::super::raster::{Mask, Raster};
use super::*;
use kentos_contracts::{ImageEntity, ImageFields};

/// The corners of a boundary, without a repeated one and without the first again at the end; none without an area's
/// three.
fn corners(ctx: &Ctx, ring: &[P3]) -> Option<Vec<P3>> {
    let mut ring: Vec<P3> = ring.iter().map(|p| ctx.full.point(*p)).collect();
    ring.dedup();
    if ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    (ring.len() >= 3 && ring.iter().all(|p| p.iter().all(|v| v.is_finite()))).then_some(ring)
}

/// A corner list as a closed path's fields.
fn path_of(
    base: EntityBase,
    ring: Vec<P3>,
    zs: Option<Vec<Option<f64>>>,
    line: bool,
) -> PathEntity {
    PathEntity {
        space_separator: None,
        ms: None,
        base,
        pts: ring.into_iter().map(xy).collect(),
        bulges: None,
        holes: None,
        zs,
        parts: None,
        closed: line,
        widths: None,
    }
}

fn xy(p: P3) -> Vec2 {
    v(p[0], p[1])
}

/// Whether KentOS shows a file: a PNG or a JPEG by its name.
fn shows(file: &str) -> bool {
    let name = file.to_lowercase();
    [".png", ".jpg", ".jpeg"].iter().any(|e| name.ends_with(e))
}

impl Emitter<'_> {
    /// A WIPEOUT is a mask (docs/adr/0310, 9227): an area of the drawing's background over what is drawn before it, its
    /// frame drawn as the drawing's WIPEOUTVARIABLES say. One KentOS wrote is its own polygon again, while the file
    /// still has it where it was.
    pub(super) fn wipeout(
        &mut self,
        ctx: &Ctx,
        e: &Parsed,
        ring: &[P3],
        raster: &Raster,
        mut base: EntityBase,
    ) {
        const WHAT: &str = "Maske (WIPEOUT)";
        if e.meta.as_ref().is_some_and(|m| m.arm)
            && let Some(k) = self.mask_rest.iter().position(|r| r == raster)
        {
            // Another part of the mask before it.
            self.mask_rest.remove(k);
            return;
        }
        let z = ring.first().map_or(0.0, |p| p[2]);
        let own = e
            .meta
            .as_ref()
            .filter(|_| ctx.full.is_identity())
            .and_then(|m| m.wipeout.as_deref())
            .and_then(|json| serde_json::from_str::<Mask>(json).ok())
            .filter(|m| m.level().unwrap_or(0.0) == z)
            .and_then(|m| m.rasters().map(|r| (m, r)))
            .filter(|(_, r)| r.first() == Some(raster));
        if let Some((mask, rasters)) = own {
            self.mask_rest.extend(rasters.into_iter().skip(1));
            base.look.wipeout = Some(kentos_contracts::look::Wipeout { frame: mask.frame });
            return self.push(Entity::Polygon(PathEntity {
                space_separator: None,
                ms: None,
                base,
                pts: mask.pts,
                bulges: mask.bulges,
                holes: None,
                zs: mask.zs,
                parts: mask.parts,
                closed: false,
                widths: None,
            }));
        }
        let Some(ring) = corners(ctx, ring) else {
            return self.skip(WHAT, "sınırının üç köşesi yok", e.line);
        };
        base.look.wipeout = Some(kentos_contracts::look::Wipeout {
            frame: self.wipeout_frames,
        });
        // Its corners' Zs (docs/adr/9407 decision 27), as a face's.
        let zs = Self::heights(Map3::IDENTITY, e, ring.iter().copied(), false);
        self.push(Entity::Polygon(path_of(base, ring, zs, false)));
        self.note(
            WHAT,
            "çizimin zemin rengiyle dolan maske alanı olarak alındı; kendinden önce çizileni örter",
            e.line,
        );
    }

    /// An IMAGE is a picture linked to the file its IMAGEDEF names (docs/adr/9502); where KentOS has no such picture
    /// its frame shows where it is, and the report says why.
    pub(super) fn image(
        &mut self,
        ctx: &Ctx,
        e: &Parsed,
        (ring, def, shown): (&[P3], Option<u64>, &ImageGroups),
        base: EntityBase,
    ) {
        const WHAT: &str = "Görüntü (IMAGE)";
        let file = def
            .and_then(|h| self.images.get(&h).cloned())
            .filter(|f| !f.trim().is_empty());
        let made = match &file {
            None => Err("dosyası adlandırılmamış"),
            Some(file) => self.picture(ctx, e, shown, file),
        };
        let why = match made {
            Ok(image) => {
                if shown.toned {
                    self.note(
                        WHAT,
                        "parlaklık ve karşıtlık ayarı alınmadı; resim kendi renkleriyle görünür",
                        e.line,
                    );
                }
                if shown.raster.fade > 90 {
                    self.note(WHAT, "solması en çok yüzde 90 olarak alındı", e.line);
                }
                return self.push(Entity::Image(ImageEntity { base, image }));
            }
            Err(why) => why,
        };
        let named = file.map_or_else(String::new, |f| format!("“{f}” "));
        let Some(ring) = corners(ctx, ring) else {
            return self.skip(
                "IMAGE",
                &format!("{named}raster görüntüsünün {why}, boyu da yok; alınmadı"),
                e.line,
            );
        };
        // Its corners' Zs (docs/adr/9407 decision 27), as a face's.
        let zs = Self::heights(Map3::IDENTITY, e, ring.iter().copied(), false);
        self.push(Entity::Polyline(path_of(base, ring, zs, true)));
        self.note(
            WHAT,
            &format!(
                "{named}görüntüsünün {why}; resim olarak alınamadı, yerini gösteren çerçevesi alındı"
            ),
            e.line,
        );
    }

    /// The picture an IMAGE is, or why it is none of KentOS's, in words that go after “its”.
    fn picture(
        &self,
        ctx: &Ctx,
        e: &Parsed,
        shown: &ImageGroups,
        file: &str,
    ) -> Result<ImageFields, &'static str> {
        if !shows(file) {
            return Err("dosyası PNG ya da JPEG değil");
        }
        if ctx.definition {
            return Err("yeri bir blok tanımının içi (blok resim taşımaz)");
        }
        if shown.inverted {
            return Err("kırpması sınırın dışını gösteriyor");
        }
        if shown.u[2] != 0.0 || shown.v[2] != 0.0 || !ctx.full.keeps_level() {
            return Err("düzlemi eğik");
        }
        let r = &shown.raster;
        let (placed, kept) = if ctx.full.is_identity() {
            let kept = e
                .meta
                .as_ref()
                .and_then(|m| m.picture.as_deref())
                .and_then(|json| serde_json::from_str::<ImageFields>(json).ok());
            (r.clone(), kept)
        } else {
            let placed = Raster {
                p: ctx.tf.apply(r.p),
                u: ctx.tf.linear(r.u),
                v: ctx.tf.linear(r.v),
                ..r.clone()
            };
            (placed, None)
        };
        placed.image(file, Self::plane_z(ctx.full, e, shown.p), kept)
    }
}
