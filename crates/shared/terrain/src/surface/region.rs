//! A closed area in plan a surface is measured in.

/// A boundary: its outer ring and holes, straight edges, in plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub outer: Vec<[f64; 2]>,
    pub holes: Vec<Vec<[f64; 2]>>,
}
