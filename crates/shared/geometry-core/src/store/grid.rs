//! The one cell grid of the neighbour searches (plan/geometri.md GM-08, ADR 9406 §2): things by the squares of a grid
//! they fall in or cover, keyed by the cell's column and row with the quick hash ([`super::quick`]).
//!
//! A place's cell is `⌊(p − origin) / side⌋` each way; a grid with no origin takes `0.0` off, which changes no bit.
//! A search walks a span of cells columns in turn, each column's rows in turn, and a cell's things in the order they
//! were put, so one that takes the first it finds finds the same one everywhere. The cells themselves are walked in
//! the order the hash sets; no answer may hang on that order, and [`walking_backwards`] lets a test show that one
//! does not.

use std::cell::Cell as Flag;

use super::quick::QuickMap;
use crate::vec2::Vec2;

/// A cell: its column and its row.
pub type Cell = (i64, i64);

/// A table by cell, with the quick hash.
pub type CellMap<V> = QuickMap<Cell, V>;

/// The cell of `p` in a grid of cells `side` wide whose first cell's corner is at the origin: `⌊p / side⌋` each way.
/// A value past the whole numbers gives the first or the last of them, NaN 0.
#[inline]
pub fn cell_of(p: Vec2, side: f64) -> Cell {
    ((p.x / side).floor() as i64, (p.y / side).floor() as i64)
}

thread_local! {
    /// The cell tables walked backwards on this thread ([`walking_backwards`]).
    static BACKWARDS: Flag<bool> = const { Flag::new(false) };
}

/// Runs `f` with every cell table on this thread walked backwards ([`walk`], [`CellGrid::cells`]): a test's way to
/// show that an answer does not hang on the order of the cells, which the hash sets.
pub fn walking_backwards<R>(f: impl FnOnce() -> R) -> R {
    /// Puts the walk back as it was, also when `f` panics.
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            BACKWARDS.set(self.0);
        }
    }
    let _restore = Restore(BACKWARDS.replace(true));
    f()
}

/// The entries of a cell table in its walk: the order its hash sets, or backwards inside [`walking_backwards`].
pub fn walk<V>(map: &CellMap<V>) -> impl Iterator<Item = (&Cell, &V)> {
    let backwards = BACKWARDS.get();
    let ahead = (!backwards).then(|| map.iter());
    let back = backwards.then(|| map.iter().collect::<Vec<_>>().into_iter().rev());
    ahead
        .into_iter()
        .flatten()
        .chain(back.into_iter().flatten())
}

/// Things by the cells of a square grid: put in the cell a place falls in, or in every cell of a span.
#[derive(Clone, Debug)]
pub struct CellGrid<T> {
    side: f64,
    origin: Vec2,
    cells: CellMap<Vec<T>>,
}

impl<T> CellGrid<T> {
    /// An empty grid of cells `side` wide, its first cell's corner at the origin.
    pub fn new(side: f64) -> Self {
        Self::from_corner(side, Vec2::new(0.0, 0.0))
    }

    /// An empty grid of cells `side` wide, its first cell's corner at `origin`.
    pub fn from_corner(side: f64, origin: Vec2) -> Self {
        CellGrid {
            side,
            origin,
            cells: CellMap::default(),
        }
    }

    /// The cell of a place.
    #[inline]
    pub fn cell(&self, p: Vec2) -> Cell {
        cell_of(p - self.origin, self.side)
    }

    /// Puts `item` in the cell of `p`.
    #[inline]
    pub fn put(&mut self, p: Vec2, item: T) {
        let cell = self.cell(p);
        self.put_in(cell, item);
    }

    /// Puts `item` in `cell`.
    #[inline]
    pub fn put_in(&mut self, cell: Cell, item: T) {
        self.entry(cell).push(item);
    }

    /// The things of `cell`, to change; made empty when it has none.
    #[inline]
    pub fn entry(&mut self, cell: Cell) -> &mut Vec<T> {
        self.cells.entry(cell).or_default()
    }

    /// Puts `item` in every cell from `lo` to `hi`, columns in turn.
    pub fn put_over(&mut self, lo: Cell, hi: Cell, item: T)
    where
        T: Clone,
    {
        for c in lo.0..=hi.0 {
            for r in lo.1..=hi.1 {
                self.put_in((c, r), item.clone());
            }
        }
    }

    /// The things of `cell`, in the order they were put.
    #[inline]
    pub fn at(&self, cell: Cell) -> &[T] {
        self.cells.get(&cell).map_or(&[], Vec::as_slice)
    }

    /// The things of `cell`, to change.
    #[inline]
    pub fn at_mut(&mut self, cell: Cell) -> Option<&mut Vec<T>> {
        self.cells.get_mut(&cell)
    }

    /// The things of the cells from `lo` to `hi`: columns in turn, each column's rows in turn.
    pub fn over(&self, lo: Cell, hi: Cell) -> impl Iterator<Item = &T> {
        (lo.0..=hi.0).flat_map(move |c| (lo.1..=hi.1).flat_map(move |r| self.at((c, r))))
    }

    /// The things of `cell` and of the eight round it, in the order of [`over`](Self::over). The grid ends at the
    /// first and the last whole number: nothing lies past them.
    pub fn around(&self, cell: Cell) -> impl Iterator<Item = &T> {
        let (c, r) = cell;
        let lo = (c.saturating_sub(1), r.saturating_sub(1));
        let hi = (c.saturating_add(1), r.saturating_add(1));
        self.over(lo, hi)
    }

    /// Every cell that holds something, with its things, in the walk's order ([`walk`]).
    pub fn cells(&self) -> impl Iterator<Item = (Cell, &[T])> {
        walk(&self.cells).map(|(c, things)| (*c, things.as_slice()))
    }

    /// How many cells hold something.
    #[inline]
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether no cell holds anything.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_s_cell_is_its_floor_over_the_side_from_the_corner() {
        let g: CellGrid<u8> = CellGrid::new(0.5);
        assert_eq!(g.cell(Vec2::new(1.2, -0.2)), (2, -1));
        assert_eq!(g.cell(Vec2::new(-0.0, 0.5)), (0, 1));
        assert_eq!(
            cell_of(Vec2::new(f64::NAN, f64::INFINITY), 1.0),
            (0, i64::MAX)
        );
        let g: CellGrid<u8> = CellGrid::from_corner(10.0, Vec2::new(486_000.0, 4_420_000.0));
        assert_eq!(g.cell(Vec2::new(486_015.0, 4_419_999.5)), (1, -1));
    }

    #[test]
    fn neighbours_go_by_column_then_row_and_a_cell_s_things_in_order() {
        let mut g = CellGrid::new(1.0);
        for (k, (c, r)) in [(1, 1), (0, 2), (2, 0), (1, 1), (0, 0), (3, 3)]
            .into_iter()
            .enumerate()
        {
            g.put_in((c, r), k);
        }
        let near: Vec<usize> = g.around((1, 1)).copied().collect();
        assert_eq!(near, [4, 1, 0, 3, 2]);
        assert_eq!(g.at((1, 1)), [0, 3]);
        assert!(g.at((5, 5)).is_empty());
        assert_eq!(g.over((2, 0), (3, 3)).copied().collect::<Vec<_>>(), [2, 5]);
    }

    #[test]
    fn a_span_is_put_in_every_cell_of_it() {
        let mut g = CellGrid::new(1.0);
        g.put_over((-1, 0), (0, 2), 'a');
        assert_eq!(g.len(), 6);
        assert!(g.cells().all(|(_, things)| things == ['a']));
    }

    #[test]
    fn the_grid_ends_at_the_last_whole_number() {
        let mut g = CellGrid::new(1.0);
        g.put(Vec2::new(f64::INFINITY, 0.0), 1);
        g.put(Vec2::new(f64::NEG_INFINITY, 0.0), 2);
        // No overflow, and the far end is not a neighbour.
        assert_eq!(g.around((i64::MAX, 0)).copied().collect::<Vec<_>>(), [1]);
        assert_eq!(g.around((i64::MIN, 0)).copied().collect::<Vec<_>>(), [2]);
    }

    #[test]
    fn a_walk_backwards_is_the_walk_reversed_and_ends_with_its_run() {
        let mut g = CellGrid::new(1.0);
        for k in 0..64 {
            g.put_in((k % 8, k / 8), k);
        }
        let ahead: Vec<Cell> = g.cells().map(|(c, _)| c).collect();
        let mut back: Vec<Cell> = walking_backwards(|| g.cells().map(|(c, _)| c).collect());
        back.reverse();
        assert_eq!(ahead, back);
        assert_eq!(g.cells().map(|(c, _)| c).collect::<Vec<_>>(), ahead);
        let caught = std::panic::catch_unwind(|| walking_backwards(|| -> u8 { panic!("inside") }));
        assert!(caught.is_err());
        assert_eq!(g.cells().map(|(c, _)| c).collect::<Vec<_>>(), ahead);
    }
}
