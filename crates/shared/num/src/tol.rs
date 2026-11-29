//! Named tolerances (docs/adr/9403 §9, docs/specs/numeric-policy.md §5): how far apart two quantities may be and still
//! be one, said by a name and by what it measures instead of a bare `1e-9`. A tolerance decides; it never repairs a
//! result (CLAUDE.md §23.3). The values are the ones the code wrote by hand, so a name changes no answer.

/// What a tolerance measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    /// A length or a place's coordinate, metres.
    Length,
    /// An angle, radians.
    Angle,
    /// A number without a unit: a sine, a cosine, a cross product of unit vectors.
    Ratio,
}

/// A tolerance and what it measures. Its value is read by its measure ([`Tolerance::metres`], [`Tolerance::radians`],
/// [`Tolerance::ratio_value`]); reading it as another is a mistake, refused when the build evaluates it (a `const`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    value: f64,
    measure: Measure,
}

impl Tolerance {
    pub const fn length(metres: f64) -> Self {
        Self {
            value: metres,
            measure: Measure::Length,
        }
    }

    pub const fn angle(radians: f64) -> Self {
        Self {
            value: radians,
            measure: Measure::Angle,
        }
    }

    pub const fn ratio(value: f64) -> Self {
        Self {
            value,
            measure: Measure::Ratio,
        }
    }

    pub const fn measure(self) -> Measure {
        self.measure
    }

    /// The tolerance in metres; a length's only.
    pub const fn metres(self) -> f64 {
        assert!(
            matches!(self.measure, Measure::Length),
            "not a length's tolerance"
        );
        self.value
    }

    /// The tolerance in radians; an angle's only.
    pub const fn radians(self) -> f64 {
        assert!(
            matches!(self.measure, Measure::Angle),
            "not an angle's tolerance"
        );
        self.value
    }

    /// The tolerance as a number without a unit; a ratio's only.
    pub const fn ratio_value(self) -> f64 {
        assert!(
            matches!(self.measure, Measure::Ratio),
            "not a ratio's tolerance"
        );
        self.value
    }
}

/// Two places, lengths or heights closer than this are one: a nanometre. Far below any measurement, and at the
/// coordinates of a projected grid (about 4.4 · 10⁶ m north) about one double's step, so a difference of coordinates
/// that small is the rounding's.
pub const SAME_PLACE: Tolerance = Tolerance::length(1e-9);

/// A place this near a vertex, an edge or a face is on it: a micrometre. The intersection core's vertices and the
/// drawn objects' ends that meet.
pub const TOUCH: Tolerance = Tolerance::length(1e-6);

/// A length below this is none: nothing is divided by it, no direction is taken from it.
pub const NO_LENGTH: Tolerance = Tolerance::length(1e-12);

/// Two directions are parallel when the sine of the angle between them (the cross product of their unit vectors) is
/// at most this.
pub const PARALLEL: Tolerance = Tolerance::ratio(1e-12);

/// Two angles closer than this are one, radians.
pub const ANGLE: Tolerance = Tolerance::angle(1e-12);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tolerance_reads_by_what_it_measures() {
        const PLACE: f64 = SAME_PLACE.metres();
        assert_eq!(PLACE, 1e-9);
        assert_eq!(TOUCH.metres(), 1e-6);
        assert_eq!(NO_LENGTH.metres(), 1e-12);
        assert_eq!(PARALLEL.ratio_value(), 1e-12);
        assert_eq!(ANGLE.radians(), 1e-12);
        assert_eq!(ANGLE.measure(), Measure::Angle);
    }

    #[test]
    #[should_panic(expected = "not a length's tolerance")]
    fn an_angle_is_no_length() {
        let _ = ANGLE.metres();
    }
}
