//! Sol's independent D1 public-client oracle; all expected fractions use u128.
//! This deliberately enumerates possible exponents instead of following the
//! implementation's normalisation loop. No production helpers derive answers.
use music_comp_discrete_maths::ratio::{PositiveRatio, RatioError, multiples};
use std::num::NonZeroU32;

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn expected(n: u64, d: u64, a: u64, b: u64) -> (u128, u128, i64) {
    let mut found = None;
    for k in -32_i64..=32 {
        let ap = u128::from(a).pow(k.unsigned_abs() as u32);
        let bp = u128::from(b).pow(k.unsigned_abs() as u32);
        let (rn, rd) = if k >= 0 {
            (u128::from(n) * bp, u128::from(d) * ap)
        } else {
            (u128::from(n) * ap, u128::from(d) * bp)
        };
        let g = gcd(rn, rd);
        let (rn, rd) = (rn / g, rd / g);
        if rn >= rd && rn * u128::from(b) < rd * u128::from(a) {
            assert!(found.is_none(), "nonunique independent exponent");
            found = Some((rn, rd, k));
        }
    }
    found.expect("small-grid exponent is within the enumerated interval")
}

fn assert_reduction(n: u64, d: u64, a: u64, b: u64, want: (u64, u64, i64)) {
    let q = PositiveRatio::new(n, d).unwrap();
    let p = PositiveRatio::new(a, b).unwrap();
    let got = q.reduce(p).unwrap();
    assert_eq!(
        (
            got.ratio().numerator(),
            got.ratio().denominator(),
            got.periods()
        ),
        want,
        "q={n}/{d}, P={a}/{b}"
    );
}

fn rational_grid() -> (u64, u64) {
    let (mut passed, mut bounded_errors) = (0, 0);
    for n in 1..=32_u64 {
        for d in 1..=32_u64 {
            let q = PositiveRatio::new(n, d).unwrap();
            let g = gcd(u128::from(n), u128::from(d));
            assert_eq!(u128::from(q.numerator()), u128::from(n) / g);
            assert_eq!(u128::from(q.denominator()), u128::from(d) / g);
            for a in 2..=8_u64 {
                for b in 1..a {
                    let period = PositiveRatio::new(a, b).unwrap();
                    assert_eq!(
                        q.cmp(&period),
                        (u128::from(n) * u128::from(b)).cmp(&(u128::from(a) * u128::from(d)))
                    );
                    let (rn, rd, k) = expected(n, d, a, b);
                    let got = q.reduce(period);
                    if rn > u128::from(u64::MAX) || rd > u128::from(u64::MAX) {
                        assert!(got.is_err(), "unrepresentable {n}/{d} at {a}/{b}");
                        bounded_errors += 1;
                    } else {
                        let got =
                            got.unwrap_or_else(|e| panic!("representable {n}/{d} at {a}/{b}: {e}"));
                        let r = got.ratio();
                        assert_eq!(
                            (
                                u128::from(r.numerator()),
                                u128::from(r.denominator()),
                                got.periods()
                            ),
                            (rn, rd, k),
                            "q={n}/{d}, P={a}/{b}"
                        );
                        assert_eq!(
                            gcd(u128::from(r.numerator()), u128::from(r.denominator())),
                            1
                        );
                        passed += 1;
                    }
                }
            }
        }
    }
    (passed, bounded_errors)
}

fn octaves() -> usize {
    let mut inputs = (1..=4096_u32).collect::<Vec<_>>();
    for bit in 0..32 {
        let p = 1_u64 << bit;
        for n in [p - 1, p, p + 1] {
            if let Ok(n) = u32::try_from(n) {
                if n != 0 {
                    inputs.push(n);
                }
            }
        }
    }
    inputs.push(u32::MAX);
    inputs.sort_unstable();
    inputs.dedup();
    for &n in &inputs {
        let mut den = 1_u64;
        let mut k = 0_i64;
        while den * 2 <= u64::from(n) {
            den *= 2;
            k += 1;
        }
        let g = gcd(u128::from(n), u128::from(den));
        let want = (u128::from(n) / g, u128::from(den) / g, k);
        let got = PositiveRatio::octave(NonZeroU32::new(n).unwrap());
        assert_eq!(
            (
                u128::from(got.ratio().numerator()),
                u128::from(got.ratio().denominator()),
                got.periods()
            ),
            want,
            "octave n={n}"
        );
        assert_eq!(
            u128::from(got.ratio().numerator()) * 2_u128.pow(k as u32),
            u128::from(n) * u128::from(got.ratio().denominator())
        );
        let generic = PositiveRatio::new(u64::from(n), 1)
            .unwrap()
            .reduce(PositiveRatio::new(2, 1).unwrap())
            .unwrap();
        assert_eq!(generic.ratio().numerator(), got.ratio().numerator());
        assert_eq!(generic.ratio().denominator(), got.ratio().denominator());
        assert_eq!(generic.periods(), got.periods());
    }
    inputs.len()
}

fn boundaries() {
    for (n, d) in [(0, 0), (0, 1), (1, 0), (u64::MAX, 0)] {
        assert!(PositiveRatio::new(n, d).is_err());
    }
    for (a, b) in [(1, 1), (1, 2), (u64::MAX, u64::MAX)] {
        assert!(
            PositiveRatio::new(7, 4)
                .unwrap()
                .reduce(PositiveRatio::new(a, b).unwrap())
                .is_err()
        );
    }
    let m = u64::MAX;
    assert_reduction(m, m - 1, m, m - 1, (1, 1, 1));
    assert_reduction(m - 1, m, m, m - 1, (1, 1, -1));
    assert_reduction(m, m - 1, m - 1, m - 2, (m, m - 1, 0));
    assert_reduction(1, 1, m, m - 1, (1, 1, 0));
    assert_reduction(1, m, m, 1, (1, 1, -1));
    assert_reduction(m, 1, m, 1, (1, 1, 1));
    assert_reduction(3, 4, 2, 1, (3, 2, -1));
    assert_reduction(10, 1, 3, 1, (10, 9, 2));
    let near_one = PositiveRatio::new(m, m - 1).unwrap();
    assert!(PositiveRatio::new(2, 1).unwrap().reduce(near_one).is_err());
    assert!(PositiveRatio::new(1, 2).unwrap().reduce(near_one).is_err());
    // Cross-cancellation must precede multiplication: the exact result fits.
    assert_reduction(m, (m - 1) / 2, 3, 2, ((m / 3) * 2, (m - 1) / 2, 1));
}

fn large_ordering() -> usize {
    let components = [
        1,
        2,
        3,
        1_u64 << 31,
        u64::from(u32::MAX),
        1_u64 << 63,
        u64::MAX - 1,
        u64::MAX,
    ];
    let fractions = components
        .into_iter()
        .flat_map(|n| {
            components
                .into_iter()
                .map(move |d| (n, d, PositiveRatio::new(n, d).unwrap()))
        })
        .collect::<Vec<_>>();
    let mut count = 0;
    for &(n, d, q) in &fractions {
        for &(a, b, p) in &fractions {
            assert_eq!(
                q.cmp(&p),
                (u128::from(n) * u128::from(b)).cmp(&(u128::from(a) * u128::from(d)))
            );
            count += 1;
        }
    }
    count
}

fn floating() {
    for x in [
        0.0,
        -0.0,
        -1.0,
        f64::MIN,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(multiples(x, 1).is_err());
    }
    assert!(multiples(110.0, 0).is_err());
    assert!(multiples(f64::MAX, 2).is_err());
    assert_eq!(multiples(f64::MAX, 1).unwrap().next(), Some((1, f64::MAX)));
    for (x, max) in [
        (110.0, 16),
        (0.1, 1024),
        (f64::from_bits(1), 128),
        (f64::MIN_POSITIVE, 128),
    ] {
        let mut count = 0;
        for (n, y) in multiples(x, max).unwrap() {
            count += 1;
            assert_eq!(n, count);
            assert_eq!(y.to_bits(), (x * f64::from(n)).to_bits());
        }
        assert_eq!(count, max);
    }
    let mut one = multiples(0.3, 1).unwrap();
    assert_eq!(one.next(), Some((1, 0.3)));
    assert_eq!(one.next(), None);
    assert_eq!(one.next(), None);
    let mut huge = multiples(f64::from_bits(1), u32::MAX).unwrap();
    assert_eq!(huge.next(), Some((1, f64::from_bits(1))));
    assert_eq!(huge.next(), Some((2, f64::from_bits(2))));
    let last = huge.nth((u32::MAX - 3) as usize);
    assert_eq!(
        last,
        Some((u32::MAX, f64::from_bits(1) * f64::from(u32::MAX)))
    );
    assert_eq!(huge.next(), None);
    assert_eq!(huge.next_back(), None);
    let mut backwards = multiples(1.0, u32::MAX).unwrap();
    assert_eq!(backwards.next_back(), Some((u32::MAX, f64::from(u32::MAX))));
    assert_eq!(backwards.nth_back((u32::MAX - 2) as usize), Some((1, 1.0)));
    assert_eq!(backwards.next(), None);
    let edge = f64::MAX / f64::from(u32::MAX);
    assert_eq!(
        multiples(edge, u32::MAX).is_ok(),
        (edge * f64::from(u32::MAX)).is_finite()
    );
}

fn main() {
    fn is_error<E: std::error::Error>() {}
    is_error::<RatioError>();
    let (rational, expected_overflow) = rational_grid();
    let octave = octaves();
    boundaries();
    let comparisons = large_ordering();
    floating();
    println!(
        "Sol D1 independent public-client oracle: {rational} exact rational reductions, {expected_overflow} expected overflow results, {octave} octave inputs, {comparisons} large-component comparisons; near-one, domain and floating-bit checks passed."
    );
}
