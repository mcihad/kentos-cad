//! The dense systems against the independent reference in `fixtures/linalg/v1/dense.json` (each step in exact
//! fractions, rounded to the nearest double, in Python; a square root from an integer one;
//! scripts/fixtures/linalg_cases.py): bit for bit. The stack's 3×3 Cholesky factor and forward substitution are the
//! same steps and give the same bits.

use kentos_linalg::dense::{Cholesky, Definite, Dense, Lu};
use kentos_linalg::small::{self, Pivot};
use serde_json::Value;

use crate::cases::{Got, load, numbers, report, same};

fn matrix(flat: &[f64], n: usize) -> Dense {
    Dense::from_rows(n, flat.to_vec()).expect("n × n entries")
}

/// Whether the factor's answers are the reference's: its entries, a solve, L⁻¹ and A⁻¹, or the refused column.
fn cholesky_matches(a: &Dense, b: &[f64], rule: Definite, want: &Value) -> bool {
    match Cholesky::factor(a, rule) {
        Err(column) => want["refused"].as_u64() == Some(column as u64),
        Ok(f) => {
            let n = f.size();
            let l: Vec<f64> = (0..n * n).map(|k| f.get(k / n, k % n)).collect();
            if n == 3 && !stack_agrees(a, b, rule, &l) {
                return false;
            }
            same(&Got::Many(l), &want["l"])
                && same(&Got::Many(f.solve(b)), &want["solve"])
                && same(
                    &Got::Many(f.lower_inverse().into_vec()),
                    &want["lower_inverse"],
                )
                && same(&Got::Many(f.inverse().into_vec()), &want["inverse"])
        }
    }
}

/// `small::cholesky::<3>`, `small::forward::<3>` and `small::lower_inverse::<3>` against the dense factor's bits.
fn stack_agrees(a: &Dense, b: &[f64], rule: Definite, l: &[f64]) -> bool {
    let rows: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| a.get(i, j)));
    let Ok(stack) = small::cholesky(rows, rule) else {
        return false;
    };
    let dense = Cholesky::factor(a, rule).expect("factored");
    let mut y = b.to_vec();
    dense.forward(&mut y);
    let z = small::forward(&stack, [b[0], b[1], b[2]]);
    let bits = |s: &[f64], d: &[f64]| s.iter().zip(d).all(|(s, d)| s.to_bits() == d.to_bits());
    bits(stack.as_flattened(), l)
        && bits(&z, &y)
        && bits(
            small::lower_inverse(&stack).as_flattened(),
            dense.lower_inverse().as_slice(),
        )
}

fn lu_matches(a: Dense, b: &[f64], c: &[f64], pivot: Pivot, want: &Value) -> bool {
    match Lu::factor(a, pivot) {
        None => want.is_null(),
        Some(lu) => {
            let mut tmp = Vec::new();
            let (mut x, mut y) = (b.to_vec(), c.to_vec());
            lu.solve(&mut x, &mut tmp);
            lu.solve(&mut y, &mut tmp);
            same(&Got::Many(x), &want["x"]) && same(&Got::Many(y), &want["y"])
        }
    }
}

#[test]
fn every_case_is_the_reference_s_double() {
    let file = load("dense");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() > 900, "{} cases", cases.len());
    let mut failures = Vec::new();
    for c in cases {
        let op = c[1].as_str().expect("operation");
        let args: Vec<Vec<f64>> = c[2]
            .as_array()
            .expect("inputs")
            .iter()
            .map(numbers)
            .collect();
        let n = args[1].len();
        let a = matrix(&args[0], n);
        let share = |i: usize| args.get(i).map_or(f64::NAN, |v| v[0]);
        let ok = match op {
            "cholesky_positive" => cholesky_matches(&a, &args[1], Definite::Positive, &c[3]),
            "cholesky_own" => {
                cholesky_matches(&a, &args[1], Definite::RelativeToOwn(share(2)), &c[3])
            }
            "cholesky_largest" => {
                cholesky_matches(&a, &args[1], Definite::RelativeToLargest(share(2)), &c[3])
            }
            "lu_exact" => lu_matches(a, &args[1], &args[2], Pivot::Exact, &c[3]),
            "lu_absolute" => lu_matches(a, &args[1], &args[2], Pivot::Absolute(share(3)), &c[3]),
            "lu_diagonal" => lu_matches(
                a,
                &args[1],
                &args[2],
                Pivot::RelativeToDiagonal(share(3)),
                &c[3],
            ),
            "lu_largest" => lu_matches(
                a,
                &args[1],
                &args[2],
                Pivot::RelativeToLargest(share(3)),
                &c[3],
            ),
            other => panic!("unknown operation {other}"),
        };
        if !ok {
            failures.push(format!("{} {op} {args:?}: ≠ {}", c[0], c[3]));
        }
    }
    report(&failures, cases.len());
}
