//! The one quick hash of the geometry and the documents (plan/geometri.md GM-08, ADR 9406 §2). Ids (an `f64`'s bits),
//! slots given in turn, grid cells (two whole numbers) and short keys are looked up hundreds of thousands of times at
//! once, where the standard hash's protection against chosen keys only costs time.
//!
//! Each word is xored into the state and multiplied by an odd constant to 128 bits; the product's two halves are
//! xored. The high half carries the word's high bits down into the low ones a table's buckets are read from: a whole
//! number's `f64` has its low bits zero, and a multiply alone would leave them zero. The state starts from π's
//! fractional bits, not zero: from zero, cell `(0, b)` and cell `(−1, −b − 1)` would hash alike. Integers only, so the
//! same keys give the same hashes, and a table walks them in the same order, on every platform and in every run.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// The multiplier: 2⁶⁴/π, rounded to the odd number above it.
const K: u64 = 0x517c_c1b7_2722_0a95;

/// The state a hash starts from: π's first 64 fractional bits.
const SEED: u64 = 0x243f_6a88_85a3_08d3;

/// The quick hasher; its tables are [`QuickMap`] and [`QuickSet`].
#[derive(Clone, Copy, Debug)]
pub struct QuickHasher(u64);

impl Default for QuickHasher {
    #[inline]
    fn default() -> Self {
        QuickHasher(SEED)
    }
}

impl QuickHasher {
    /// One word into the state.
    #[inline]
    fn add(&mut self, word: u64) {
        let full = u128::from(self.0 ^ word) * u128::from(K);
        self.0 = (full as u64) ^ ((full >> 64) as u64);
    }
}

impl Hasher for QuickHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    /// Bytes eight at a time, read little-endian on every platform; the last few one at a time.
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for &word in words {
            self.add(u64::from_le_bytes(word));
        }
        for &b in rest {
            self.add(u64::from(b));
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u16(&mut self, n: u16) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }

    #[inline]
    fn write_u128(&mut self, n: u128) {
        self.add(n as u64);
        self.add((n >> 64) as u64);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }
}

/// The quick hash's builder, for a table of any kind.
pub type Quick = BuildHasherDefault<QuickHasher>;

/// A table with the quick hash.
pub type QuickMap<K, V> = HashMap<K, V, Quick>;

/// A set with the quick hash.
pub type QuickSet<K> = HashSet<K, Quick>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, Hash};

    fn hash(key: impl Hash) -> u64 {
        Quick::default().hash_one(key)
    }

    /// The hashes worked out by hand with whole numbers (128-bit products): the same on every platform, and a change
    /// of the hash is a change of these.
    #[test]
    fn the_hashes_are_the_worked_ones() {
        assert_eq!(hash(7u32), 0x5afa_aae3_14fd_8b25);
        assert_eq!(hash(0u64), 0xf47f_f458_fddb_808f);
        assert_eq!(hash(1.0f64.to_bits()), 0xbe1c_60ba_667d_d1c8);
        assert_eq!(hash((-2.5f64).to_bits()), 0xdd04_48b2_9654_ab67);
        assert_eq!(hash((3i64, -4i64)), 0x0471_dfe5_081c_595b);
        assert_eq!(hash("kot"), 0xef4c_6a0d_c254_3541);
        let mut h = QuickHasher::default();
        h.write(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(h.finish(), 0x62fe_8a7d_fca5_9850);
    }

    /// How many of 2¹⁶ buckets (a hash's low bits) 2¹⁶ keys fall into; a random hash fills about 63 % of them.
    fn buckets<T: Hash>(keys: impl Iterator<Item = T>) -> usize {
        let mask = (1u64 << 16) - 1;
        keys.map(|k| hash(k) & mask).collect::<HashSet<u64>>().len()
    }

    #[test]
    fn slots_ids_and_cells_spread_over_the_buckets() {
        // Slots given in turn; ids, whole numbers whose `f64` bits end in zeros; a block of cells.
        let slots = buckets(0..65_536u32);
        let ids = buckets((0..65_536u64).map(|n| (n as f64).to_bits()));
        let cells =
            buckets((0..256i64).flat_map(|x| (0..256i64).map(move |y| (x + 7_593, y - 69_062))));
        let round = buckets((-128..128i64).flat_map(|x| (-128..128i64).map(move |y| (x, y))));
        for (what, n) in [
            ("slots", slots),
            ("ids", ids),
            ("cells", cells),
            ("round", round),
        ] {
            assert!(n > 40_000, "{what}: {n} buckets");
        }
    }

    #[test]
    fn cells_round_the_origin_hash_apart() {
        // From a zero state (0, b) and (−1, −b − 1) would share their whole hash.
        let mut all: Vec<u64> = (-256..256i64)
            .flat_map(|x| (-256..256i64).map(move |y| hash((x, y))))
            .collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 512 * 512);
    }
}
