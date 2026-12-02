//! The order of a sparse symmetric matrix's unknowns that keeps its envelope narrow: reverse Cuthill–McKee (Cuthill
//! and McKee 1969) from a pseudo-peripheral node (George and Liu 1979).

/// Reverse Cuthill–McKee over a graph given by each node's neighbours, each once (no node its own): the nodes in their
/// new order. Component by component (each from its lowest-numbered node), the walk starts at a pseudo-peripheral
/// node (George and Liu's search: from the component's node of least degree, the last level's node of least degree
/// while the levels grow deeper) and takes each node's unvisited neighbours by increasing degree, ties by number; the
/// whole is reversed.
pub fn reverse_cuthill_mckee(neighbours: &[Vec<usize>]) -> Vec<usize> {
    let n = neighbours.len();
    let degree = |v: usize| neighbours[v].len();
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);
    // The levels from `root` within its component, by breadth first search (`mark` holds the visit's stamp).
    let mut mark = vec![usize::MAX; n];
    let mut stamp = 0usize;
    let mut levels = |root: usize, mark: &mut Vec<usize>| -> Vec<Vec<usize>> {
        stamp += 1;
        mark[root] = stamp;
        let mut out = vec![vec![root]];
        loop {
            let mut next = Vec::new();
            for &v in out.last().map_or(&[][..], |l| l.as_slice()) {
                for &w in &neighbours[v] {
                    if mark[w] != stamp {
                        mark[w] = stamp;
                        next.push(w);
                    }
                }
            }
            if next.is_empty() {
                return out;
            }
            out.push(next);
        }
    };
    for first in 0..n {
        if seen[first] {
            continue;
        }
        // The component's node of least degree, ties by number.
        let component: Vec<usize> = levels(first, &mut mark).into_iter().flatten().collect();
        let mut root = component
            .iter()
            .copied()
            .min_by_key(|&v| (degree(v), v))
            .unwrap_or(first);
        let mut depth = levels(root, &mut mark).len();
        loop {
            let last = levels(root, &mut mark).pop().unwrap_or_default();
            let Some(far) = last.iter().copied().min_by_key(|&v| (degree(v), v)) else {
                break;
            };
            let deeper = levels(far, &mut mark).len();
            if deeper > depth {
                root = far;
                depth = deeper;
            } else {
                break;
            }
        }
        // Cuthill–McKee from the root.
        seen[root] = true;
        let start = order.len();
        order.push(root);
        let mut k = start;
        while k < order.len() {
            let v = order[k];
            let mut next: Vec<usize> = neighbours[v]
                .iter()
                .copied()
                .filter(|&w| !seen[w])
                .collect();
            next.sort_by_key(|&w| (degree(w), w));
            for w in next {
                seen[w] = true;
                order.push(w);
            }
            k += 1;
        }
    }
    order.reverse();
    order
}
