//! The sparse systems against the independent reference in `fixtures/linalg/v1/sparse.json` (each step in exact
//! fractions, rounded to the nearest double, in Python; a square root from an integer one;
//! scripts/fixtures/linalg_cases.py): bit for bit. Beside it, what the envelope and the rows' factor are for: the
//! order narrows a ring's band, the envelope's factor agrees with the dense one, a row in the span is dropped.

use kentos_linalg::dense::{Cholesky, Definite, Dense};
use kentos_linalg::sparse::{Envelope, GramFactor, SparseRow, reverse_cuthill_mckee};
use serde_json::Value;

use crate::cases::{Got, load, number, numbers, report, same};

fn indices(v: &Value) -> Vec<usize> {
    v.as_array()
        .expect("indices")
        .iter()
        .map(|x| usize::try_from(x.as_u64().expect("index")).expect("an index"))
        .collect()
}

/// The rule an operation's name gives (`…_positive`, `…_own`, `…_largest`), its share the last input when it has one.
fn rule(op: &str, share: Option<&Value>) -> Definite {
    let share = || number(&share.expect("a share")[0]);
    if op.ends_with("_positive") {
        Definite::Positive
    } else if op.ends_with("_own") {
        Definite::RelativeToOwn(share())
    } else {
        Definite::RelativeToLargest(share())
    }
}

/// The envelope's factor, solve and inverse within the envelope, or the refused row, against the reference's.
fn envelope_matches(op: &str, args: &Value, want: &Value) -> bool {
    let first = indices(&args[0]);
    let entries = numbers(&args[1]);
    let b = numbers(&args[2]);
    let n = first.len();
    let mut a = Envelope::new(first.clone());
    let places: Vec<(usize, usize)> = (0..n)
        .flat_map(|i| (first[i]..=i).map(move |j| (i, j)))
        .collect();
    for (&(i, j), &v) in places.iter().zip(&entries) {
        a.add(i, j, v);
    }
    match a.cholesky(rule(op, args.get(3))) {
        Err(row) => want["refused"].as_u64() == Some(row as u64),
        Ok(f) => {
            let z = f.inverse();
            let l: Vec<f64> = places.iter().map(|&(i, j)| f.get(i, j)).collect();
            let inverse: Vec<f64> = places.iter().map(|&(i, j)| z.get(i, j)).collect();
            same(&Got::Many(l), &want["l"])
                && same(&Got::Many(f.solve(&b)), &want["solve"])
                && same(&Got::Many(inverse), &want["inverse"])
        }
    }
}

/// The rows' factor: which rows it kept, dropped and found of no length, a solve, the least-norm solution and a
/// vector's part outside the rows' span, against the reference's.
fn gram_matches(op: &str, args: &Value, want: &Value) -> bool {
    let rows: Vec<SparseRow> = args[0]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| {
            row.as_array()
                .expect("a row")
                .iter()
                .map(|e| {
                    let c = usize::try_from(e[0].as_u64().expect("a column")).expect("a column");
                    (c, number(&e[1]))
                })
                .collect()
        })
        .collect();
    let columns = indices(&args[1])[0];
    let r = numbers(&args[2]);
    let v = numbers(&args[3]);
    let f = GramFactor::new(&rows, columns, rule(op, args.get(4)));
    let b: Vec<f64> = f.kept().iter().map(|&i| r[i]).collect();
    f.kept() == indices(&want["kept"])
        && f.dropped() == indices(&want["dropped"])
        && f.zero() == indices(&want["zero"])
        && f.rank() == f.kept().len()
        && same(&Got::Many(f.solve(&b)), &want["y"])
        && same(&Got::Many(f.least_norm(&rows, &b, columns)), &want["x"])
        && same(&Got::Many(f.null_part(&rows, &v)), &want["null"])
}

#[test]
fn every_sparse_case_matches_the_reference() {
    let file = load("sparse");
    let cases = file["cases"].as_array().expect("cases");
    let mut failures = Vec::new();
    for (k, case) in cases.iter().enumerate() {
        let (kind, op, args, want) = (&case[0], case[1].as_str().expect("op"), &case[2], &case[3]);
        let ok = if op == "rcm" {
            let graph: Vec<Vec<usize>> = args[0]
                .as_array()
                .expect("graph")
                .iter()
                .map(indices)
                .collect();
            reverse_cuthill_mckee(&graph) == indices(want)
        } else if op.starts_with("envelope_") {
            envelope_matches(op, args, want)
        } else if op.starts_with("gram_") {
            gram_matches(op, args, want)
        } else {
            false
        };
        if !ok {
            failures.push(format!("#{k} {kind} {op}"));
        }
    }
    report(&failures, cases.len());
}

/// A ring of `n` nodes with chords every `step`: neighbours sorted.
fn ring(n: usize, step: usize) -> Vec<Vec<usize>> {
    let mut g = vec![Vec::new(); n];
    for i in 0..n {
        for d in [1, step] {
            let j = (i + d) % n;
            if j != i && !g[i].contains(&j) {
                g[i].push(j);
                g[j].push(i);
            }
        }
    }
    for v in &mut g {
        v.sort_unstable();
    }
    g
}

/// A positive definite matrix on the graph: each edge a 2×2 Laplacian of weight 1 + (i·j mod 7)/10, the diagonal
/// raised by 0.5 at every third node.
fn matrix(g: &[Vec<usize>]) -> Vec<Vec<f64>> {
    let n = g.len();
    let mut m = vec![vec![0.0; n]; n];
    for (i, list) in g.iter().enumerate() {
        for &j in list {
            if j > i {
                let w = 1.0 + ((i * j) % 7) as f64 / 10.0;
                m[i][i] += w;
                m[j][j] += w;
                m[i][j] -= w;
                m[j][i] -= w;
            }
        }
        if i % 3 == 0 {
            m[i][i] += 0.5;
        }
    }
    m
}

#[test]
fn the_order_is_a_permutation_and_narrows_a_ring() {
    let g = ring(40, 2);
    let order = reverse_cuthill_mckee(&g);
    let mut sorted = order.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, (0..40).collect::<Vec<_>>());
    let mut at = vec![0usize; 40];
    for (p, &v) in order.iter().enumerate() {
        at[v] = p;
    }
    let band = |pos: &dyn Fn(usize) -> usize| {
        (0..40)
            .flat_map(|i| g[i].iter().map(move |&j| (i, j)))
            .map(|(i, j)| pos(i).abs_diff(pos(j)))
            .max()
            .unwrap_or(0)
    };
    // The natural numbering joins 0 to 39 and 38 (bandwidth 39); the new order walks the ring's two arms side by
    // side, four nodes a level (two each side), so a neighbour is at most two levels' worth away.
    assert_eq!(band(&|v| v), 39);
    assert!(band(&|v| at[v]) <= 7, "{}", band(&|v| at[v]));
}

#[test]
fn two_components_and_a_lone_node_are_all_ordered() {
    let mut g = ring(6, 1);
    g.extend(vec![vec![]]);
    let mut h = ring(5, 1);
    for list in &mut h {
        for v in list.iter_mut() {
            *v += 7;
        }
    }
    g.extend(h);
    let order = reverse_cuthill_mckee(&g);
    let mut sorted = order.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, (0..12).collect::<Vec<_>>());
}

#[test]
fn the_envelope_solve_and_inverse_are_the_dense_ones() {
    let g = ring(30, 3);
    let order = reverse_cuthill_mckee(&g);
    let mut at = vec![0usize; 30];
    for (p, &v) in order.iter().enumerate() {
        at[v] = p;
    }
    let m = matrix(&g);
    // Permuted: P·M·Pᵀ in the envelope, M itself dense.
    let mut first: Vec<usize> = (0..30).collect();
    for i in 0..30 {
        for &j in &g[i] {
            let (p, q) = (at[i], at[j]);
            if q < p {
                first[p] = first[p].min(q);
            }
        }
    }
    let mut env = Envelope::new(first);
    let mut dense = Dense::new(30);
    for i in 0..30 {
        for j in 0..30 {
            if m[i][j] != 0.0 {
                dense.add(i, j, m[i][j]);
                if at[i] >= at[j] {
                    env.add(at[i], at[j], m[i][j]);
                }
            }
        }
    }
    let rule = Definite::RelativeToOwn(1e-10);
    let b: Vec<f64> = (0..30).map(|i| kentos_num::sin(i as f64 * 0.37)).collect();
    let pb: Vec<f64> = (0..30).map(|p| b[order[p]]).collect();
    let factor = env.cholesky(rule).expect("positive definite");
    let x = factor.solve(&pb);
    let dense_factor = Cholesky::factor(&dense, rule).expect("positive definite");
    let want = dense_factor.solve(&b);
    for i in 0..30 {
        assert!((x[at[i]] - want[i]).abs() < 1e-12, "x[{i}]");
    }
    let z = factor.inverse();
    let q = dense_factor.inverse();
    for i in 0..30 {
        assert!(
            (z.get(at[i], at[i]) - q.get(i, i)).abs() < 1e-12,
            "Z[{i}][{i}]"
        );
        for &j in &g[i] {
            assert!(
                (z.get(at[i], at[j]) - q.get(i, j)).abs() < 1e-12,
                "Z[{i}][{j}]"
            );
        }
    }
}

#[test]
fn a_floating_part_fails_at_its_pivot() {
    // Two nodes joined, neither held: singular (the second pivot is 0).
    let mut env = Envelope::new(vec![0, 0]);
    env.add(0, 0, 1.0);
    env.add(1, 0, -1.0);
    env.add(1, 1, 1.0);
    assert_eq!(env.cholesky(Definite::RelativeToOwn(1e-10)).err(), Some(1));
}

#[test]
fn an_entry_outside_the_envelope_reads_as_nan_in_the_inverse() {
    // A path 0 – 1 – 2: row 2 starts at column 1, so (2, 0) lies outside.
    let mut env = Envelope::new(vec![0, 0, 1]);
    for (i, j, v) in [
        (0, 0, 2.0),
        (1, 0, -1.0),
        (1, 1, 2.0),
        (2, 1, -1.0),
        (2, 2, 2.0),
    ] {
        env.add(i, j, v);
    }
    let f = env.cholesky(Definite::Positive).expect("positive definite");
    assert_eq!(f.get(2, 0), 0.0);
    let z = f.inverse();
    assert_eq!(z.size(), 3);
    assert!(z.get(2, 0).is_nan() && z.get(0, 2).is_nan());
    assert!((z.get(1, 1) - 1.0).abs() < 1e-15);
}

#[test]
fn rows_in_the_span_are_dropped() {
    let rows: Vec<SparseRow> = vec![
        vec![(0, 1.0), (1, 1.0)],
        vec![(1, 2.0), (2, 1.0)],
        vec![(0, 2.0), (1, 4.0), (2, 1.0)], // the first plus the second
        vec![],
        vec![(2, 3.0)],
    ];
    let f = GramFactor::new(&rows, 3, Definite::RelativeToOwn(1e-14));
    assert_eq!(
        (f.kept(), f.dropped(), f.zero()),
        (&[0, 1, 4][..], &[2][..], &[3][..])
    );
    // Square and independent: the least-norm solution is the solution.
    let x = f.least_norm(&rows, &[3.0, 7.0, 6.0], 3);
    assert!((x[0] - 0.5).abs() < 1e-12 && (x[1] - 2.5).abs() < 1e-12 && (x[2] - 2.0).abs() < 1e-12);
    let n = f.null_part(&rows, &[1.0, 2.0, 3.0]);
    assert!(n.iter().all(|v| v.abs() < 1e-12));
}
