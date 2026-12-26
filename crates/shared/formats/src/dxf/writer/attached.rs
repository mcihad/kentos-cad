//! The objects entities need beside them (docs/adr/9502), gathered while the entities are written and put in the
//! OBJECTS section: a picture's IMAGEDEF (one a file) and its IMAGEDEF_REACTOR, their dictionary (ACAD_IMAGE_DICT) and
//! what all pictures share (RASTERVARIABLES); what all masks share (WIPEOUTVARIABLES); a clipped insert's extension
//! dictionary, its ACAD_FILTER dictionary and its SPATIAL_FILTER. A drawing with none of them has none of these.

use std::collections::BTreeMap;

use kentos_contracts::{ClipFrame, DrawingUnit, DxfPicture, Vec2};

use super::{Handles, Out};

/// A class as CLASSES names it: record, C++ class, application, proxy flags, whether it is an entity.
pub(super) type Class = (&'static str, &'static str, &'static str, &'static str, bool);

/// What a picture's IMAGE names: its IMAGEDEF and the reactor of this one.
pub(super) struct Named {
    pub definition: u64,
    pub reactor: u64,
}

struct Definition {
    handle: u64,
    picture: DxfPicture,
    reactors: Vec<u64>,
}

#[derive(Default)]
pub(super) struct Attached {
    /// The IMAGEDEFs by their file.
    definitions: BTreeMap<String, Definition>,
    /// The definitions' dictionary and the pictures' shared variables.
    pictures: Option<(u64, u64)>,
    /// The masks' shared variables, and whether one shows its frame, or one does not.
    masks: Option<u64>,
    framed: [bool; 2],
    /// How the clipped inserts' frames show: hidden, on the screen, on paper too.
    clips: [bool; 3],
    /// Whether an object has a web address.
    links: bool,
    /// The reactors and filters, written as they come.
    out: Out,
}

impl Attached {
    /// The objects of an IMAGE `image` showing `picture`.
    pub fn picture(&mut self, handles: &mut Handles, picture: &DxfPicture, image: u64) -> Named {
        self.pictures
            .get_or_insert_with(|| (handles.take(), handles.take()));
        let definition = self
            .definitions
            .entry(picture.path.clone())
            .or_insert_with(|| Definition {
                handle: handles.take(),
                picture: picture.clone(),
                reactors: Vec::new(),
            });
        let reactor = handles.take();
        definition.reactors.push(reactor);
        let o = &mut self.out;
        o.str(0, "IMAGEDEF_REACTOR");
        o.handle(5, reactor);
        o.handle(330, image);
        o.str(100, "AcDbRasterImageDefReactor");
        o.int(90, 2);
        o.handle(330, image);
        Named {
            definition: definition.handle,
            reactor,
        }
    }

    /// A mask is written, its frame shown or not: the format has one switch for every mask.
    pub fn mask(&mut self, handles: &mut Handles, frame: bool) {
        self.masks.get_or_insert_with(|| handles.take());
        self.framed[usize::from(frame)] = true;
    }

    /// Whether some masks show their frames and some do not.
    pub fn frames_differ(&self) -> bool {
        self.framed == [true, true]
    }

    /// An insert is clipped, its frame shown as `frame`: the format has one switch for every clipped insert.
    pub fn clip(&mut self, frame: ClipFrame) {
        self.clips[match frame {
            ClipFrame::Hide => 0,
            ClipFrame::Show => 1,
            ClipFrame::Plot => 2,
        }] = true;
    }

    /// How the clipped inserts' frames show at most; none when no insert is clipped.
    pub fn clip_frame(&self) -> Option<ClipFrame> {
        match self.clips {
            [_, _, true] => Some(ClipFrame::Plot),
            [_, true, _] => Some(ClipFrame::Show),
            [true, ..] => Some(ClipFrame::Hide),
            _ => None,
        }
    }

    /// Whether the clipped inserts' frames show in more than one way.
    pub fn clip_frames_differ(&self) -> bool {
        self.clips.iter().filter(|c| **c).count() > 1
    }

    /// An object's web address is written.
    pub fn link(&mut self) {
        self.links = true;
    }

    pub fn links(&self) -> bool {
        self.links
    }

    /// The extension dictionary `dictionary` of the insert `insert`, clipped by `ring` in its block's own coordinates.
    pub fn filter(&mut self, handles: &mut Handles, dictionary: u64, insert: u64, ring: &[Vec2]) {
        let (filters, filter) = (handles.take(), handles.take());
        let o = &mut self.out;
        for (own, owner, name, entry) in [
            (dictionary, insert, "ACAD_FILTER", filters),
            (filters, dictionary, "SPATIAL", filter),
        ] {
            o.str(0, "DICTIONARY");
            o.handle(5, own);
            o.handle(330, owner);
            o.str(100, "AcDbDictionary");
            // The entries are the dictionary's own.
            o.int(280, 1);
            o.int(281, 1);
            o.str(3, name);
            o.handle(360, entry);
        }
        o.str(0, "SPATIAL_FILTER");
        o.handle(5, filter);
        o.handle(330, filters);
        o.str(100, "AcDbFilter");
        o.str(100, "AcDbSpatialFilter");
        o.int(70, i64::try_from(ring.len()).unwrap_or(i64::MAX));
        for p in ring {
            o.xy(10, *p);
        }
        for (code, x) in [(210, 0.0), (220, 0.0), (230, 1.0)] {
            o.real(code, x);
        }
        o.xyz(11, Vec2 { x: 0.0, y: 0.0 });
        // On, with no cut in front or behind.
        o.int(71, 1);
        o.int(72, 0);
        o.int(73, 0);
        // The boundary is in the block's own coordinates already: both matrices change nothing.
        for x in crate::dxf::clips::IDENTITY
            .iter()
            .chain(&crate::dxf::clips::IDENTITY)
        {
            o.real(40, *x);
        }
    }

    /// The classes the objects gathered are of.
    pub fn classes(&self) -> Vec<Class> {
        let mut out: Vec<Class> = Vec::new();
        if self.pictures.is_some() {
            out.extend([
                ("IMAGE", "AcDbRasterImage", "ISM", "127", true),
                ("IMAGEDEF", "AcDbRasterImageDef", "ISM", "0", false),
                (
                    "IMAGEDEF_REACTOR",
                    "AcDbRasterImageDefReactor",
                    "ISM",
                    "1",
                    false,
                ),
            ]);
        }
        if self.masks.is_some() {
            out.extend([
                ("WIPEOUT", "AcDbWipeout", "WipeOut", "127", true),
                (
                    "WIPEOUTVARIABLES",
                    "AcDbWipeoutVariables",
                    "WipeOut",
                    "0",
                    false,
                ),
            ]);
        }
        if self.clip_frame().is_some() {
            out.push((
                "SPATIAL_FILTER",
                "AcDbSpatialFilter",
                "ObjectDBX Classes",
                "0",
                false,
            ));
        }
        out
    }

    /// The root dictionary's entries (each name and object), and the objects; `root` the root dictionary, `unit` the
    /// file's unit.
    pub fn finish(self, root: u64, unit: DrawingUnit) -> (Vec<(&'static str, u64)>, Out) {
        let mut out = self.out;
        let mut entries = Vec::new();
        if let Some((dictionary, variables)) = self.pictures {
            entries.push(("ACAD_IMAGE_DICT", dictionary));
            entries.push(("ACAD_IMAGE_VARS", variables));
            out.str(0, "DICTIONARY");
            out.handle(5, dictionary);
            out.handle(330, root);
            out.str(100, "AcDbDictionary");
            out.int(281, 1);
            let mut names: Vec<String> = Vec::new();
            for d in self.definitions.values() {
                let name = entry_name(&d.picture.path, &names);
                out.str(3, &name);
                out.handle(350, d.handle);
                names.push(name.to_uppercase());
            }
            for d in self.definitions.values() {
                out.str(0, "IMAGEDEF");
                out.handle(5, d.handle);
                out.str(102, "{ACAD_REACTORS");
                out.handle(330, dictionary);
                for r in &d.reactors {
                    out.handle(330, *r);
                }
                out.str(102, "}");
                out.handle(330, dictionary);
                out.str(100, "AcDbRasterImageDef");
                out.int(90, 0);
                out.str(1, &super::blocks::one_line(&d.picture.path));
                let (w, h) = (f64::from(d.picture.width), f64::from(d.picture.height));
                out.real(10, w);
                out.real(20, h);
                // A pixel's own size: none is known, so one that makes the picture a unit wide.
                out.real(11, 1.0 / w);
                out.real(21, 1.0 / w);
                out.int(280, 1);
                out.int(281, 0);
            }
            out.str(0, "RASTERVARIABLES");
            out.handle(5, variables);
            out.handle(330, root);
            out.str(100, "AcDbRasterVariables");
            out.int(90, 0);
            // No frame round a picture, as KentOS draws it; high quality; the drawing's unit.
            out.int(70, 0);
            out.int(71, 1);
            out.int(72, raster_unit(unit));
        }
        if let Some(variables) = self.masks {
            entries.push(("ACAD_WIPEOUT_VARS", variables));
            out.str(0, "WIPEOUTVARIABLES");
            out.handle(5, variables);
            out.handle(330, root);
            out.str(100, "AcDbWipeoutVariables");
            out.int(70, i64::from(self.framed[1]));
        }
        (entries, out)
    }
}

/// RASTERVARIABLES' unit of the drawing (72).
fn raster_unit(unit: DrawingUnit) -> i64 {
    match unit {
        DrawingUnit::Mm => 1,
        DrawingUnit::Cm => 2,
        DrawingUnit::M => 3,
        DrawingUnit::In => 5,
        DrawingUnit::Ft => 6,
    }
}

/// A definition's name in its dictionary: its file's without folder and extension, numbered when another has it.
fn entry_name(path: &str, taken: &[String]) -> String {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s).trim();
    let stem = super::layers::valid_name(if stem.is_empty() { "Resim" } else { stem });
    let mut name = stem.clone();
    let mut n = 2;
    while taken.contains(&name.to_uppercase()) {
        name = format!("{stem} ({n})");
        n += 1;
    }
    name
}
