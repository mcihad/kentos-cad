//! A version 8 plan's settlement and construction smart objects read as zoning signs (usage review G30-43,
//! docs/adr/9379): each becomes a point with the MPYY sign of the system library that says the same (the building
//! order and storeys over the gardens; TAKS; KAKS; Emsal; Yençok), its values written as the zoning profile's fields
//! (`imar-plani`: Nizam, KatAdedi, OnCekme, YanCekme, ArkaCekme, TAKS, KAKS, Hmax). The sign reads its own values until
//! Sembolleri bağla binds it to the decision area it stands in; then it reads the area's.
//!
//! The NCZ object's circle is 2 × 10 m across at an object size of one (symbols.rs); MPYY's circle signs are as large
//! as their circle, so a circle sign takes 20 × size metres on the ground; a text sign (Emsal, Yençok) as high as the
//! NCZ's line of text (0.5 × 10 m). TAKS over KAKS in one NCZ circle is two MPYY signs side by side, as the legend
//! draws them.

use std::collections::BTreeMap;

use crate::format::{Entity, SmartClass};
use crate::symbols::{R, fixed, fold, places, setting, shown};

/// A zoning sign to write: its MPYY sign, its values, where it stands from the object's point (metres, before the
/// object's turn) and its size on the ground (metres).
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub symbol: &'static str,
    pub attrs: BTreeMap<String, String>,
    pub offset: (f64, f64),
    pub size: f64,
}

const SETTLEMENT: &str = "mpyy.uip.yapi-duzeni.kat-adedi";
const TAKS: &str = "mpyy.uip.yapi-duzeni.taban-alani-kat-sayisi-taks";
const KAKS: &str = "mpyy.uip.yapi-duzeni.kat-alani-kat-sayisi-kaks-emsal";
const EMSAL: &str = "mpyy.uip.yapi-duzeni.emsal";
const HEIGHT: &str = "mpyy.uip.yapi-duzeni.bina-yuksekligi";

/// An order as the zoning profile's value list codes it (`yapi-nizami`: Ayrık A, İkiz I, Bitişik B, Blok BL); another
/// word as it is written.
fn order(nizam: &str) -> String {
    match fold(nizam).as_str() {
        "AYRIK" | "A" => "A".to_owned(),
        "IKIZ" | "I" => "I".to_owned(),
        "BITISIK" | "B" => "B".to_owned(),
        "BLOK" | "BL" => "BL".to_owned(),
        _ => nizam.trim().to_owned(),
    }
}

/// The zoning signs a settlement or construction smart object says, at an object size of `size`; none for another
/// class or one that says nothing a sign holds.
pub fn signs(e: &Entity, size: f64) -> Vec<Sign> {
    let circle = 2.0 * R * size;
    let text = 0.5 * R * size;
    let one = |pairs: &[(&str, Option<String>)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .filter_map(|(k, v)| v.clone().map(|v| ((*k).to_owned(), v)))
            .collect()
    };
    match e.smart {
        SmartClass::Settlement => {
            let attrs = one(&[
                ("Nizam", shown(e, "nizam").map(|n| order(&n))),
                ("KatAdedi", shown(e, "kat")),
                ("OnCekme", shown(e, "txtOn")),
                ("YanCekme", shown(e, "txtYan")),
                ("ArkaCekme", shown(e, "txtArka")),
            ]);
            if attrs.is_empty() {
                return Vec::new();
            }
            vec![Sign {
                symbol: SETTLEMENT,
                attrs,
                offset: (0.0, 0.0),
                size: circle,
            }]
        }
        SmartClass::Construction => {
            // The ratios as the plan prints them: at the object's places (`0.3` reads `0.30`).
            let at = places(e);
            let number = |name: &str| shown(e, name).map(|v| fixed(&v, at));
            let mut out = Vec::new();
            let taks = number("taks");
            let kaks = number("kaks");
            // The drawer's own switch: ratios unless the object says Emsal (`choiceType` 0).
            let ratios = setting(e, "choiceType").unwrap_or("1") != "0";
            if ratios && (taks.is_some() || kaks.is_some()) {
                // Side by side when both are said, as the legend draws its two circles: a fifth of a circle apart.
                let both = taks.is_some() && kaks.is_some();
                let half = if both { 0.6 * circle } else { 0.0 };
                if let Some(t) = taks {
                    out.push(Sign {
                        symbol: TAKS,
                        attrs: BTreeMap::from([("TAKS".to_owned(), t)]),
                        offset: (-half, 0.0),
                        size: circle,
                    });
                }
                if let Some(k) = kaks {
                    out.push(Sign {
                        symbol: KAKS,
                        attrs: BTreeMap::from([("KAKS".to_owned(), k)]),
                        offset: (half, 0.0),
                        size: circle,
                    });
                }
                return out;
            }
            // Emsal and the height as lines of text, one under the other, a line and a half apart and centred on
            // the object's point together.
            let emsal = number("emsal");
            // A height in storeys is no Hmax: only metres (or no unit) are taken.
            let metres = |unit: &str| {
                shown(e, unit).is_none_or(|u| matches!(fold(&u).as_str(), "M" | "METRE"))
            };
            let height = number("hmax")
                .filter(|_| metres("HmaxType"))
                .or_else(|| number("yEncok").filter(|_| metres("YencokType")));
            let half = if emsal.is_some() && height.is_some() {
                0.75 * text
            } else {
                0.0
            };
            if let Some(v) = emsal {
                out.push(Sign {
                    symbol: EMSAL,
                    attrs: BTreeMap::from([("KAKS".to_owned(), v)]),
                    offset: (0.0, half),
                    size: text,
                });
            }
            if let Some(v) = height {
                out.push(Sign {
                    symbol: HEIGHT,
                    attrs: BTreeMap::from([("Hmax".to_owned(), v)]),
                    offset: (0.0, -half),
                    size: text,
                });
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Whether a construction's signs leave out a least TAKS or KAKS it says: the zoning profile has no field for them.
pub fn drops_minimum(e: &Entity) -> bool {
    e.smart == SmartClass::Construction
        && setting(e, "choiceType").unwrap_or("1") != "0"
        && (shown(e, "minTaks").is_some() || shown(e, "minKaks").is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::SmartProperty;

    fn object(class: SmartClass, props: &[(&str, &str, bool)]) -> Entity {
        Entity {
            smart: class,
            properties: props
                .iter()
                .map(|(n, v, null)| SmartProperty {
                    name: (*n).into(),
                    value: (*v).into(),
                    display: String::new(),
                    user: true,
                    null: *null,
                })
                .collect(),
            ..Entity::default()
        }
    }

    fn values(s: &Sign) -> Vec<(&str, &str)> {
        s.attrs
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }

    #[test]
    fn a_settlement_is_one_sign_with_the_profile_s_order_code_and_its_gardens() {
        let e = object(
            SmartClass::Settlement,
            &[
                ("nizam", "İkiz", false),
                ("kat", "4", false),
                ("txtOn", "5", false),
                ("txtArka", "0", true),
                ("txtYan", "3", false),
            ],
        );
        let signs = signs(&e, 0.5);
        assert_eq!(signs.len(), 1);
        assert_eq!(signs[0].symbol, SETTLEMENT);
        assert_eq!(
            values(&signs[0]),
            [
                ("KatAdedi", "4"),
                ("Nizam", "I"),
                ("OnCekme", "5"),
                ("YanCekme", "3")
            ]
        );
        // As large as the NCZ's circle: 2 × 10 m × 0.5.
        assert_eq!(signs[0].size, 10.0);
        assert_eq!(
            order("Yarı bitişik"),
            "Yarı bitişik",
            "another word is kept, not guessed"
        );
    }

    #[test]
    fn taks_and_kaks_are_two_signs_side_by_side_at_the_object_s_places() {
        let e = object(
            SmartClass::Construction,
            &[
                ("choiceType", "1", false),
                ("numberOfDecimalPlace", "2", false),
                ("taks", "0.3", false),
                ("kaks", "0.9", false),
                ("minKaks", "0.6", false),
            ],
        );
        let signs = signs(&e, 1.0);
        assert_eq!(
            signs
                .iter()
                .map(|s| (s.symbol, s.offset, s.size))
                .collect::<Vec<_>>(),
            [(TAKS, (-12.0, 0.0), 20.0), (KAKS, (12.0, 0.0), 20.0)]
        );
        assert_eq!(values(&signs[0]), [("TAKS", "0.30")]);
        assert_eq!(values(&signs[1]), [("KAKS", "0.90")]);
        assert!(drops_minimum(&e), "the least KAKS has no field");
    }

    #[test]
    fn emsal_and_a_height_in_metres_are_text_signs_and_one_in_storeys_is_none() {
        let metres = object(
            SmartClass::Construction,
            &[
                ("choiceType", "0", false),
                ("emsal", "1.5", false),
                ("yEncok", "12.5", false),
                ("hmax", "0", true),
            ],
        );
        let signs = signs(&metres, 1.0);
        assert_eq!(
            signs
                .iter()
                .map(|s| (s.symbol, s.offset, s.size))
                .collect::<Vec<_>>(),
            [(EMSAL, (0.0, 3.75), 5.0), (HEIGHT, (0.0, -3.75), 5.0)]
        );
        assert_eq!(values(&signs[0]), [("KAKS", "1.50")]);
        assert_eq!(values(&signs[1]), [("Hmax", "12.50")]);
        let storeys = object(
            SmartClass::Construction,
            &[
                ("choiceType", "0", false),
                ("yEncok", "5", false),
                ("YencokType", "Kat", false),
            ],
        );
        assert!(
            super::signs(&storeys, 1.0).is_empty(),
            "a height in storeys is no Hmax"
        );
        assert!(
            super::signs(&object(SmartClass::Road, &[("genislik", "7", false)]), 1.0).is_empty()
        );
    }
}
