//! An unsigned integer of up to 256 bits as two halves: only what the exact paths of the lengths ([`crate::hypot`],
//! [`crate::hypot3`]) and of the difference of products ([`crate::diff_of_products`]) need.

/// The high half first, so the derived order is the integers' order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Wide {
    pub(crate) high: u128,
    pub(crate) low: u128,
}

impl Wide {
    pub(crate) const ZERO: Wide = Wide { high: 0, low: 0 };

    /// v², for any v.
    pub(crate) fn square(v: u128) -> Wide {
        const HALF: u128 = (1u128 << 64) - 1;
        let (h, l) = (v >> 64, v & HALF);
        let (ll, hl, hh) = (l * l, h * l, h * h);
        // v² = hh·2¹²⁸ + 2·hl·2⁶⁴ + ll.
        let (cross_low, cross_high) = (hl << 65, hl >> 63);
        let (low, carry) = ll.overflowing_add(cross_low);
        Wide {
            high: hh + cross_high + u128::from(carry),
            low,
        }
    }

    /// v · 2^by, for v < 2¹⁰⁸ and by ≤ 146.
    pub(crate) fn shifted(v: u128, by: i32) -> Wide {
        match by {
            0 => Wide { high: 0, low: v },
            1..=127 => Wide {
                high: v >> (128 - by),
                low: v << by,
            },
            _ => Wide {
                high: v << (by - 128),
                low: 0,
            },
        }
    }

    pub(crate) fn plus(self, other: Wide) -> Wide {
        let (low, carry) = self.low.overflowing_add(other.low);
        Wide {
            high: self.high + other.high + u128::from(carry),
            low,
        }
    }

    /// self − other, for self ≥ other.
    pub(crate) fn minus(self, other: Wide) -> Wide {
        let (low, borrow) = self.low.overflowing_sub(other.low);
        Wide {
            high: self.high - other.high - u128::from(borrow),
            low,
        }
    }

    /// How many bits it takes: 0 for zero.
    pub(crate) fn bits(self) -> i32 {
        if self.high != 0 {
            256 - self.high.leading_zeros() as i32
        } else {
            128 - self.low.leading_zeros() as i32
        }
    }

    /// Bit `at` (0 the last), for at < 256.
    pub(crate) fn bit(self, at: i32) -> bool {
        if at < 128 {
            (self.low >> at) & 1 == 1
        } else {
            (self.high >> (at - 128)) & 1 == 1
        }
    }

    /// Whether a bit under `at` is set, for at ≤ 256.
    pub(crate) fn any_under(self, at: i32) -> bool {
        match at {
            0 => false,
            1..=127 => self.low & ((1u128 << at) - 1) != 0,
            128 => self.low != 0,
            _ => self.low != 0 || self.high & (u128::MAX >> (256 - at)) != 0,
        }
    }

    /// The low 128 bits of self / 2^by, for 1 ≤ by < 256.
    pub(crate) fn shifted_down(self, by: i32) -> u128 {
        if by < 128 {
            (self.low >> by) | (self.high << (128 - by))
        } else {
            self.high >> (by - 128)
        }
    }
}
