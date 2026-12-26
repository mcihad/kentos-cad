//! What the elevations are (schema 85, docs/adr/0519 §1), read back.

use super::*;

/// Schema 85's heights (docs/adr/0519 §1): the kind (`ellipsoidal`, `orthometric`; not `unknown`, which a project
/// does not keep), the vertical system and the geoid model, checked by their rules.
pub(super) fn height_reference(r: &mut Reader<'_>) -> Result<HeightReference, KcadError> {
    let at = r.position();
    let (mut kind, mut vertical_srid, mut geoid) = (None, None, None);
    map(r, |r, key| {
        match key {
            "kind" => {
                let k_at = r.position();
                kind = Some(match text(r)?.as_str() {
                    "ellipsoidal" => HeightKind::Ellipsoidal,
                    "orthometric" => HeightKind::Orthometric,
                    other => {
                        return Err(r.fail_at(
                            Code::BadValue,
                            k_at,
                            &format!(
                                "“{other}” bir yükseklik türü değil (ellipsoidal, orthometric)"
                            ),
                        ));
                    }
                });
            }
            "verticalSrid" => vertical_srid = Some(r.uint(u64::from(u32::MAX))? as u32),
            "geoid" => {
                let (mut name, mut sha256) = (None, None);
                map(r, |r, key| {
                    match key {
                        "name" => name = Some(text(r)?),
                        "sha256" => sha256 = Some(text(r)?),
                        _ => return Err(unknown(r)),
                    }
                    Ok(())
                })?;
                geoid = Some(GeoidModel {
                    name: required(r, name, "name")?,
                    sha256,
                });
            }
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    let h = HeightReference {
        kind: required(r, kind, "kind")?,
        vertical_srid,
        geoid,
    };
    match h.problem() {
        Some((_, why)) => Err(r.fail_at(Code::BadValue, at, &why)),
        None => Ok(h),
    }
}
