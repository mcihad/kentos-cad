//! The small systems against the independent reference in `fixtures/linalg/v1/small.json` (each step in exact
//! fractions, rounded to the nearest double, in Python; a square root from an integer one, atan2 from mpmath at 320
//! bits; scripts/fixtures/linalg_cases.py): bit for bit.

use kentos_linalg::small::{self, Pivot};

use crate::cases::{Got, load, numbers, report, same};

fn square<const N: usize>(flat: &[f64]) -> [[f64; N]; N] {
    std::array::from_fn(|r| std::array::from_fn(|c| flat[r * N + c]))
}

fn solved<const N: usize>(a: &[f64], b: &[f64], pivot: Pivot) -> Got {
    match small::solve(square::<N>(a), std::array::from_fn(|i| b[i]), pivot) {
        Some(x) => Got::Many(x.to_vec()),
        None => Got::None,
    }
}

fn eigen<const N: usize>(a: &[f64]) -> Got {
    let (values, vectors) = small::sym_eigen(square::<N>(a));
    Got::Many(
        values
            .into_iter()
            .chain(vectors.into_iter().flatten())
            .collect(),
    )
}

fn answer(op: &str, a: &[Vec<f64>]) -> Got {
    if let Some(rule) = op.strip_prefix("solve_") {
        let pivot = match rule {
            "exact" => Pivot::Exact,
            "absolute" => Pivot::Absolute(a[2][0]),
            "diagonal" => Pivot::RelativeToDiagonal(a[2][0]),
            "largest" => Pivot::RelativeToLargest(a[2][0]),
            other => panic!("unknown rule {other}"),
        };
        return match a[1].len() {
            1 => solved::<1>(&a[0], &a[1], pivot),
            2 => solved::<2>(&a[0], &a[1], pivot),
            3 => solved::<3>(&a[0], &a[1], pivot),
            4 => solved::<4>(&a[0], &a[1], pivot),
            6 => solved::<6>(&a[0], &a[1], pivot),
            8 => solved::<8>(&a[0], &a[1], pivot),
            n => panic!("no case of {n} equations"),
        };
    }
    match op {
        "sym2_eigen" => {
            let e = small::sym2_eigen(a[0][0], a[0][1], a[0][2]);
            Got::Many(vec![e.larger, e.smaller, e.angle])
        }
        "sym_eigen" => match a[0].len() {
            4 => eigen::<2>(&a[0]),
            9 => eigen::<3>(&a[0]),
            16 => eigen::<4>(&a[0]),
            36 => eigen::<6>(&a[0]),
            n => panic!("no case of {n} entries"),
        },
        other => panic!("unknown operation {other}"),
    }
}

#[test]
fn every_case_is_the_reference_s_double() {
    let file = load("small");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() > 1300, "{} cases", cases.len());
    let mut failures = Vec::new();
    for c in cases {
        let op = c[1].as_str().expect("operation");
        let args: Vec<Vec<f64>> = c[2]
            .as_array()
            .expect("inputs")
            .iter()
            .map(numbers)
            .collect();
        let got = answer(op, &args);
        if !same(&got, &c[3]) {
            failures.push(format!("{} {op} {args:?}: {got:?} ≠ {}", c[0], c[3]));
        }
    }
    report(&failures, cases.len());
}

/// The elimination the NCZ sheet had: no row skipped for a zero multiplier.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // as it was: `!(p > 0)` refuses NaN too
fn every_row<const N: usize>(mut m: [[f64; N]; N], mut b: [f64; N]) -> Option<[f64; N]> {
    for col in 0..N {
        let pivot = (col..N).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if !(m[pivot][col].abs() > 0.0) {
            return None;
        }
        m.swap(col, pivot);
        b.swap(col, pivot);
        let top = m[col];
        for row in col + 1..N {
            let f = m[row][col] / top[col];
            for (v, t) in m[row].iter_mut().zip(top).skip(col) {
                *v -= f * t;
            }
            b[row] -= f * b[col];
        }
    }
    let mut x = [0.0; N];
    for row in (0..N).rev() {
        let rest: f64 = (row + 1..N).map(|k| m[row][k] * x[k]).sum();
        x[row] = (b[row] - rest) / m[row][row];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// A fixed sequence of entries: exact zeros of both signs, ones, infinities, NaN and ordinary numbers.
struct Entries(u64);

impl Entries {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let unit = (self.0 >> 11) as f64 / (1u64 << 53) as f64;
        match self.0 >> 60 {
            0..=3 => 0.0,
            4 => -0.0,
            5 => 1.0,
            6 => f64::INFINITY,
            7 => f64::NAN,
            8 => -unit * 1e-300,
            _ => unit * 20.0 - 10.0,
        }
    }
}

/// Skipping a row whose multiplier is zero, as the shared elimination does and the NCZ sheet's did not, changes no
/// answer but a zero's sign, and that only when an entry is −0 (plan/geometri.md GM-04).
#[test]
fn skipping_a_zero_multiplier_changes_at_most_a_zero_s_sign() {
    fn check<const N: usize>(q: &mut Entries) -> bool {
        let a: [[f64; N]; N] = std::array::from_fn(|_| std::array::from_fn(|_| q.next()));
        let b: [f64; N] = std::array::from_fn(|_| q.next());
        let negative_zero = a
            .iter()
            .flatten()
            .chain(&b)
            .any(|v| *v == 0.0 && v.is_sign_negative());
        let (shared, old) = (small::solve(a, b, Pivot::Exact), every_row(a, b));
        match (shared, old) {
            (None, None) => false,
            (Some(x), Some(y)) => {
                assert_eq!(x, y, "{a:?} {b:?}");
                if !negative_zero {
                    assert_eq!(x.map(f64::to_bits), y.map(f64::to_bits), "{a:?} {b:?}");
                }
                x.map(f64::to_bits) != y.map(f64::to_bits)
            }
            _ => panic!("one solves and one does not: {a:?} {b:?}"),
        }
    }
    let mut q = Entries(0x510E527FADE682D1);
    let mut signs = 0;
    for _ in 0..20_000 {
        signs += usize::from(check::<4>(&mut q)) + usize::from(check::<2>(&mut q));
    }
    // The sign does differ somewhere, so the comparison above saw the two apart.
    assert!(signs > 0);
}

/// How many doubles lie from a to b, one counted at each end: 0 for the same double (and for +0 and −0).
fn steps(a: f64, b: f64) -> u64 {
    let key = |x: f64| {
        let magnitude = (x.to_bits() & !(1u64 << 63)) as i128;
        if x.is_sign_negative() {
            -magnitude
        } else {
            magnitude
        }
    };
    (key(a) - key(b)).unsigned_abs() as u64
}

/// `sym2_eigen`'s eigenvalues against the exact ones (`fixtures/linalg/v1/sym2.json`, each the double nearest to the
/// exact value): flat ellipses of either sign, an adjustment's error ellipse and the sums of squares of points along
/// a line at map coordinates among them. The one of the larger size errs by at most 3u of itself (its two roundings
/// and the root's), the other, the determinant over it, by 5u: 3 and 5 doubles from the nearest
/// (docs/adr/9406 §5.1).
#[test]
fn the_eigenvalues_are_within_a_few_doubles_of_the_exact_ones() {
    let file = load("sym2");
    let cases = file["cases"].as_array().expect("cases");
    assert!(cases.len() >= 1200, "{} cases", cases.len());
    let (mut failures, mut worst) = (Vec::new(), [0u64; 2]);
    for c in cases {
        let a = numbers(&c[2][0]);
        let want = numbers(&c[3]);
        let e = small::sym2_eigen(a[0], a[1], a[2]);
        // The one of the larger size by the closed form, the other by the determinant.
        let (first, second) = if a[0] + a[2] >= 0.0 { (0, 1) } else { (1, 0) };
        let got = [e.larger, e.smaller];
        for (k, bound) in [(first, 3), (second, 5)] {
            let off = steps(got[k], want[k]);
            worst[k] = worst[k].max(off);
            if off > bound {
                failures.push(format!(
                    "{} sym2_eigen({:e}, {:e}, {:e}): {} {:e} is {off} doubles from {:e}",
                    c[0],
                    a[0],
                    a[1],
                    a[2],
                    ["larger", "smaller"][k],
                    got[k],
                    want[k]
                ));
            }
        }
    }
    println!(
        "the farthest: larger {}, smaller {} doubles",
        worst[0], worst[1]
    );
    report(&failures, cases.len());
}
