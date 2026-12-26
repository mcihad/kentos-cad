//! Pictures as IMAGEs and masks as WIPEOUTs (docs/adr/9503; entities.rs's Writer).

use kentos_contracts::{DxfPicture, ImageEntity, ImageFields};

use super::*;
use crate::dxf::raster::{Mask, Raster};

/// What a picture's or a mask's groups say beside its frame.
struct Shown {
    class: &'static str,
    /// IMAGEDEF and IMAGEDEF_REACTOR; a mask has none.
    named: Option<(u64, u64)>,
    /// 1 shown, 2 when it is not square to the screen too, 4 its boundary used, 8 its transparent pixels clear.
    flags: i64,
}

impl Writer<'_> {
    /// A picture's or a mask's own groups; a boundary closes by its first corner again.
    fn raster(&mut self, r: &Raster, z: Option<f64>, shown: &Shown) {
        let o = &mut *self.out;
        o.str(100, shown.class);
        o.int(90, 0);
        o.xyz_at(10, r.p, z);
        o.xyz(11, r.u);
        o.xyz(12, r.v);
        o.real(13, r.px.0);
        o.real(23, r.px.1);
        o.handle(340, shown.named.map_or(0, |n| n.0));
        o.int(70, shown.flags | if r.clip.is_some() { 4 } else { 0 });
        o.int(280, i64::from(r.clip.is_some()));
        o.int(281, 50);
        o.int(282, 50);
        o.int(283, r.fade);
        if let Some((_, reactor)) = shown.named {
            o.handle(360, reactor);
        }
        match r.clip.as_deref() {
            Some([first, rest @ ..]) => {
                o.int(71, 2);
                o.int(91, i64::try_from(rest.len() + 2).unwrap_or(i64::MAX));
                for p in std::iter::once(first).chain(rest).chain([first]) {
                    o.xy(14, *p);
                }
            }
            _ => {
                o.int(71, 1);
                o.int(91, 2);
                o.xy(14, v(-0.5, -0.5));
                o.xy(14, v(r.px.0 - 0.5, r.px.1 - 0.5));
            }
        }
    }

    /// A picture as an IMAGE naming its file (docs/adr/9503); as its frame when its size in pixels is not known.
    pub(super) fn image(&mut self, i: &ImageEntity) -> bool {
        const WHAT: &str = "Resim";
        if let Some(why) = i.image.problem() {
            self.report.skip(WHAT, &format!("yazılmadı: {why}"), 0);
            return false;
        }
        let pictures = self.pictures;
        let picture = DxfPicture::key(&i.image)
            .and_then(|k| pictures.get(&k))
            .filter(|p| p.width > 0 && p.height > 0 && !p.path.trim().is_empty());
        let Some(picture) = picture else {
            self.report.note(
                WHAT,
                "dosyası okunamadığı için piksel boyu bilinmiyor; yalnız yerini gösteren çerçevesi yazıldı",
                0,
            );
            let corners = crate::blocks::image_corners(i);
            let frame = PathEntity {
                space_separator: None,
                ms: None,
                base: i.base.clone(),
                zs: i.image.z.map(|z| vec![Some(z); corners.len()]),
                pts: corners,
                bulges: None,
                holes: None,
                parts: None,
                closed: true,
                widths: None,
            };
            return self.path(&frame, false);
        };
        let r = Raster::of_image(&i.image, (picture.width, picture.height));
        let h = self.begin("IMAGE", &i.base);
        let named = self.attached.picture(self.handles, picture, h);
        self.raster(
            &r,
            i.image.z,
            &Shown {
                class: "AcDbRasterImage",
                named: Some((named.definition, named.reactor)),
                flags: 1 | 2 | 8,
            },
        );
        for c in crate::blocks::image_corners(i) {
            self.grow(c);
        }
        let mut meta = Self::base_meta(&i.base);
        meta.z = i.image.z == Some(0.0);
        // Its own numbers; its source is the file's to say.
        meta.picture = serde_json::to_string(&ImageFields {
            asset: None,
            file: None,
            z: None,
            ..i.image.clone()
        })
        .ok();
        if !xdata::fits(&meta) {
            meta.picture = None;
        }
        self.end(meta);
        true
    }

    /// A mask as a WIPEOUT, each of its parts one (docs/adr/9503). A mask the format does not have (an island in
    /// it) goes as its outline, which covers nothing, and that is said.
    pub(super) fn mask(&mut self, p: &PathEntity) -> bool {
        const WHAT: &str = "Maske";
        let Some((mask, rasters)) =
            Mask::of(p).and_then(|m| m.rasters().map(|rasters| (m, rasters)))
        else {
            self.report.note(
                WHAT,
                "adası ya da genişliği olmayan parçası var, DXF'in maskesi (WIPEOUT) bunu taşımaz; sınırı çizgi olarak yazıldı, altını örtmez",
                0,
            );
            return self.path(p, true);
        };
        let z = mask.level();
        if z.is_none() && mask.zs.iter().flatten().any(Option::is_some) {
            self.report.note(
                WHAT,
                "köşe kotları farklı, DXF'in maskesi (WIPEOUT) düzdür; başka programlar 0 kotunda görür",
                0,
            );
        }
        let frame = mask.frame;
        let kept = serde_json::to_string(&mask).ok();
        for (k, r) in rasters.iter().enumerate() {
            self.attached.mask(self.handles, frame);
            if k == 0 {
                self.begin("WIPEOUT", &p.base);
            } else {
                // Another part: the object's data and its place in a hatch's tie are the first one's.
                let h = self.handles.take();
                self.head("WIPEOUT", &p.base, h, &[]);
            }
            self.raster(
                r,
                z,
                &Shown {
                    class: "AcDbWipeout",
                    named: None,
                    flags: 1 | 2,
                },
            );
            self.grow(r.p);
            self.grow(v(r.p.x + r.u.x, r.p.y + r.v.y));
            let mut meta = Meta {
                arm: true,
                ..Meta::default()
            };
            if k == 0 {
                meta = Self::base_meta(&p.base);
                meta.z = z == Some(0.0);
                meta.wipeout.clone_from(&kept);
                if !xdata::fits(&meta) {
                    meta.wipeout = None;
                }
            } else if kept.is_none() {
                meta.arm = false;
            }
            self.end(meta);
        }
        true
    }
}
