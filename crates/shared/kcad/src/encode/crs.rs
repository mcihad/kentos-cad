//! Schema 13's coordinate system definition in the settings
//! (docs/specs/kcad-v2.md §6.4.1, docs/adr/0168): maps whose keys are
//! fixed, written in their encoded order; a definition the reader would
//! refuse stops the writer (`kentos_contracts::crs`'s rules).

use kentos_contracts::{CrsBase, CrsDefinition, CrsPlane, CrsSystem, CustomDatum, RegistryDatum};

use super::Encoder;
use crate::cbor::Seg;
use crate::error::{Code, KcadError};

pub(super) fn registry(d: RegistryDatum) -> &'static str {
    match d {
        RegistryDatum::Turef => "TUREF",
        RegistryDatum::Ed50 => "ED50",
        RegistryDatum::Wgs84 => "WGS84",
    }
}

impl<'d> Encoder<'d> {
    /// A definition: `name`, `system`.
    pub(super) fn crs_definition(&mut self, d: &'d CrsDefinition) -> Result<(), KcadError> {
        if let Some(problem) = d.problem() {
            return Err(self.fail(Code::BadValue, &problem));
        }
        self.definition(d)
    }

    fn definition(&mut self, d: &'d CrsDefinition) -> Result<(), KcadError> {
        self.open(2, true)?;
        self.key("name");
        self.text(&d.name)?;
        self.key("system");
        self.at(Seg::Name("system"), |e| e.crs_system(&d.system))?;
        self.close();
        Ok(())
    }

    fn crs_system(&mut self, s: &'d CrsSystem) -> Result<(), KcadError> {
        match s {
            CrsSystem::Tm(t) => {
                self.open(6 + usize::from(t.latitude_of_origin.is_some()), true)?;
                self.key("kind");
                self.text("tm")?;
                self.datum(t.datum, t.custom_datum.as_deref())?;
                self.key("scaleFactor");
                self.float(t.scale_factor)?;
                self.key("falseEasting");
                self.float(t.false_easting)?;
                self.key("falseNorthing");
                self.float(t.false_northing)?;
                self.key("centralMeridian");
                self.float(t.central_meridian)?;
                if let Some(lat0) = t.latitude_of_origin {
                    self.key("latitudeOfOrigin");
                    self.float(lat0)?;
                }
                self.close();
            }
            CrsSystem::Local(l) => {
                self.open(3, true)?;
                self.key("base");
                self.at(Seg::Name("base"), |e| e.crs_base(&l.base))?;
                self.key("kind");
                self.text("local")?;
                self.key("plane");
                self.at(Seg::Name("plane"), |e| e.crs_plane(&l.plane))?;
                self.close();
            }
        }
        Ok(())
    }

    /// A definition's datum: the registry's name (`datum`) or the project's
    /// own (`customDatum`); the definition's rules made sure there is one.
    fn datum(
        &mut self,
        registry_datum: Option<RegistryDatum>,
        custom: Option<&'d CustomDatum>,
    ) -> Result<(), KcadError> {
        match (registry_datum, custom) {
            (Some(r), _) => {
                self.key("datum");
                self.text(registry(r))
            }
            (None, Some(c)) => {
                self.key("customDatum");
                self.at(Seg::Name("customDatum"), |e| e.custom_datum(c))
            }
            (None, None) => Err(self.fail(Code::BadValue, "datum yok")),
        }
    }

    fn custom_datum(&mut self, c: &'d CustomDatum) -> Result<(), KcadError> {
        self.open(2, true)?;
        self.key("name");
        self.text(&c.name)?;
        self.key("ellipsoid");
        self.at(Seg::Name("ellipsoid"), |e| {
            e.open(3, true)?;
            e.key("name");
            e.text(&c.ellipsoid.name)?;
            e.key("semiMajor");
            e.float(c.ellipsoid.semi_major)?;
            e.key("inverseFlattening");
            e.float(c.ellipsoid.inverse_flattening)?;
            e.close();
            Ok(())
        })?;
        self.close();
        Ok(())
    }

    fn crs_base(&mut self, b: &'d CrsBase) -> Result<(), KcadError> {
        self.open(1, true)?;
        match (&b.srid, &b.definition) {
            (Some(srid), _) => {
                self.key("srid");
                self.w.uint(u64::from(*srid));
            }
            (None, Some(d)) => {
                self.key("definition");
                self.at(Seg::Name("definition"), |e| e.definition(d))?;
            }
            (None, None) => return Err(self.fail(Code::BadValue, "taban yok")),
        }
        self.close();
        Ok(())
    }

    fn crs_plane(&mut self, p: &'d CrsPlane) -> Result<(), KcadError> {
        match *p {
            CrsPlane::Similarity {
                east,
                north,
                rotation,
                scale,
            } => {
                self.open(5, true)?;
                self.key("east");
                self.float(east)?;
                self.key("kind");
                self.text("similarity")?;
                self.key("north");
                self.float(north)?;
                self.key("scale");
                self.float(scale)?;
                self.key("rotation");
                self.float(rotation)?;
            }
            CrsPlane::Affine { a, b, c, d, e, f } => {
                self.open(7, true)?;
                for (k, v) in [("a", a), ("b", b), ("c", c), ("d", d), ("e", e), ("f", f)] {
                    self.key(k);
                    self.float(v)?;
                }
                self.key("kind");
                self.text("affine")?;
            }
        }
        self.close();
        Ok(())
    }
}
