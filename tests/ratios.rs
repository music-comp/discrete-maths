use std::num::NonZeroU32;

use music_comp_discrete_maths::ratio::{PositiveRatio, RatioError, multiples};

fn ratio(n: u64, d: u64) -> PositiveRatio {
    PositiveRatio::new(n, d).unwrap()
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[test]
fn physical_multiples_are_direct_and_bounded() {
    let terms: Vec<_> = multiples(110.0, 16).unwrap().collect();
    assert_eq!(terms.len(), 16);
    for (n, hz) in terms {
        assert_eq!(hz, f64::from(n) * 110.0);
    }
    assert_eq!(
        multiples(0.1, 3).unwrap().collect::<Vec<_>>(),
        [(1, 0.1), (2, 0.2), (3, 3.0 * 0.1)]
    );
    assert_eq!(multiples(2.0, 1).unwrap().next(), Some((1, 2.0)));
    let mut max = multiples(1.0, u32::MAX).unwrap();
    assert_eq!(max.next_back(), Some((u32::MAX, f64::from(u32::MAX))));
    assert_eq!(
        max.nth((u32::MAX - 3) as usize),
        Some((u32::MAX - 2, f64::from(u32::MAX - 2)))
    );
    assert_eq!(max.next(), Some((u32::MAX - 1, f64::from(u32::MAX - 1))));
    assert_eq!(max.next(), None);
    assert_eq!(max.next_back(), None);
    assert_eq!(
        multiples(1.0, u32::MAX)
            .unwrap()
            .nth((u32::MAX - 1) as usize),
        Some((u32::MAX, f64::from(u32::MAX)))
    );
}

#[test]
fn invalid_and_extreme_float_inputs() {
    for base in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(multiples(base, 1).unwrap_err(), RatioError::InvalidBase);
    }
    assert_eq!(multiples(1.0, 0).unwrap_err(), RatioError::ZeroMaximum);
    assert_eq!(
        multiples(f64::MAX, 2).unwrap_err(),
        RatioError::ProductOverflow
    );
    assert_eq!(multiples(f64::MAX, 1).unwrap().next(), Some((1, f64::MAX)));
    let tiny = f64::from_bits(1);
    assert_eq!(
        multiples(tiny, 2).unwrap().next_back(),
        Some((2, tiny * 2.0))
    );
}

#[test]
fn integer_octaves_reconstruct_and_match_general_reduction() {
    for n in (1..=4096)
        .chain((1..32).flat_map(|bit| {
            let power = 1_u32 << bit;
            [power - 1, power, power + 1]
        }))
        .chain([u32::MAX])
    {
        let octave = PositiveRatio::octave(NonZeroU32::new(n).unwrap());
        let r = octave.ratio();
        assert_eq!(gcd(r.numerator(), r.denominator()), 1);
        assert!(r >= ratio(1, 1) && r < ratio(2, 1));
        let factor = 1_u128 << octave.periods();
        assert_eq!(
            u128::from(r.numerator()) * factor,
            u128::from(n) * u128::from(r.denominator())
        );
        assert_eq!(ratio(u64::from(n), 1).reduce(ratio(2, 1)).unwrap(), octave);
    }
    for (n, a, b, k) in [(6, 3, 2, 2), (7, 7, 4, 2), (8, 1, 1, 3)] {
        let result = PositiveRatio::octave(NonZeroU32::new(n).unwrap());
        assert_eq!((result.ratio(), result.periods()), (ratio(a, b), k));
    }
}

#[test]
fn general_periods_match_independent_power_witnesses() {
    let example = ratio(3, 4).reduce(ratio(2, 1)).unwrap();
    assert_eq!((example.ratio(), example.periods()), (ratio(3, 2), -1));
    let ten = ratio(10, 1).reduce(ratio(3, 1)).unwrap();
    assert_eq!((ten.ratio(), ten.periods()), (ratio(10, 9), 2));
    for (a, b) in [(2_u64, 1_u64), (3, 1), (3, 2), (5, 3), (7, 5)] {
        for n in 1..=24_u64 {
            for d in 1..=24_u64 {
                let result = ratio(n, d).reduce(ratio(a, b)).unwrap();
                let r = result.ratio();
                assert!(r >= ratio(1, 1) && r < ratio(a, b));
                assert_eq!(gcd(r.numerator(), r.denominator()), 1);
                let k = result.periods();
                let p = u128::from(a).pow(k.unsigned_abs() as u32);
                let q = u128::from(b).pow(k.unsigned_abs() as u32);
                let (p, q) = if k < 0 { (q, p) } else { (p, q) };
                assert_eq!(
                    u128::from(n) * u128::from(r.denominator()) * q,
                    u128::from(d) * u128::from(r.numerator()) * p
                );
            }
        }
    }
    for (n, d, a, b, rn, rd, k) in [
        (3, 2, 3, 2, 1, 1, 1),
        (2, 3, 3, 2, 1, 1, -1),
        (1, 1, 3, 2, 1, 1, 0),
        (9, 4, 3, 2, 1, 1, 2),
    ] {
        let r = ratio(n, d).reduce(ratio(a, b)).unwrap();
        assert_eq!((r.ratio(), r.periods()), (ratio(rn, rd), k));
    }
}

#[test]
fn checked_arithmetic_cancels_and_rejects_limits() {
    assert_eq!(PositiveRatio::new(0, 1), Err(RatioError::ZeroComponent));
    assert_eq!(PositiveRatio::new(1, 0), Err(RatioError::ZeroComponent));
    for period in [ratio(1, 1), ratio(1, 2)] {
        assert_eq!(ratio(2, 1).reduce(period), Err(RatioError::InvalidPeriod));
    }
    let m = u64::MAX;
    assert_eq!(ratio(m, m), ratio(1, 1));
    assert!(ratio(m, m - 1) > ratio(m - 1, m));
    let p = ratio(m, m - 1);
    let same = p.reduce(p).unwrap();
    assert_eq!((same.ratio(), same.periods()), (ratio(1, 1), 1));
    let inverse = ratio(m - 1, m).reduce(p).unwrap();
    assert_eq!((inverse.ratio(), inverse.periods()), (ratio(1, 1), -1));
    assert_eq!(ratio(2, 1).reduce(p), Err(RatioError::RatioOverflow));
    assert_eq!(ratio(1, 2).reduce(p), Err(RatioError::RatioOverflow));
}

fn widened_ratio(n: u128, d: u128) -> Result<PositiveRatio, RatioError> {
    let (mut a, mut b) = (n, d);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    let n = u64::try_from(n / a).map_err(|_| RatioError::RatioOverflow)?;
    let d = u64::try_from(d / a).map_err(|_| RatioError::RatioOverflow)?;
    PositiveRatio::new(n, d)
}

#[test]
fn exact_products_and_quotients_match_widened_oracle() {
    let m = u64::MAX;
    let mut values: Vec<_> = (1..=12)
        .flat_map(|n| (1..=12).map(move |d| ratio(n, d)))
        .collect();
    for n in [1, 2, 3, 5, m / 2, m / 2 + 1, m - 2, m - 1, m] {
        for d in [1, 2, 3, m - 1, m] {
            values.push(ratio(n, d));
        }
    }
    for &a in &values {
        for &b in &values {
            let (an, ad) = (u128::from(a.numerator()), u128::from(a.denominator()));
            let (bn, bd) = (u128::from(b.numerator()), u128::from(b.denominator()));
            let product = widened_ratio(an * bn, ad * bd);
            assert_eq!(a.checked_mul(b), product);
            assert_eq!(b.checked_mul(a), product);
            assert_eq!(a.checked_div(b), widened_ratio(an * bd, ad * bn));
        }
        assert_eq!(a.checked_mul(ratio(1, 1)), Ok(a));
        assert_eq!(a.checked_div(a), Ok(ratio(1, 1)));
        assert_eq!(
            a.checked_mul(ratio(a.denominator(), a.numerator())),
            Ok(ratio(1, 1))
        );
    }
}

#[test]
fn directed_values_and_overflow_boundaries() {
    let m = u64::MAX;
    let a = ratio(m, m - 1);
    let b = ratio(m - 1, m);
    assert_eq!(a.checked_mul(b), Ok(ratio(1, 1)));
    assert_eq!(a.checked_div(a), Ok(ratio(1, 1)));
    assert_eq!(a.checked_div(b), Err(RatioError::RatioOverflow));
    assert_eq!(
        ratio(m, 1).checked_mul(ratio(2, 1)),
        Err(RatioError::RatioOverflow)
    );
    assert_eq!(
        ratio(1, m).checked_mul(ratio(1, 2)),
        Err(RatioError::RatioOverflow)
    );
    assert_eq!(
        ratio(m, 1).checked_div(ratio(1, 2)),
        Err(RatioError::RatioOverflow)
    );
    assert_eq!(
        ratio(1, m).checked_div(ratio(2, 1)),
        Err(RatioError::RatioOverflow)
    );
    assert_eq!(ratio(2, 1).checked_div(ratio(3, 2)), Ok(ratio(4, 3)));
    assert_eq!(ratio(81, 1).checked_div(ratio(80, 1)), Ok(ratio(81, 80)));
    assert_eq!(ratio(80, 1).checked_div(ratio(81, 1)), Ok(ratio(80, 81)));
    let reverse = ratio(80, 81).reduce(ratio(2, 1)).unwrap();
    assert_eq!((reverse.ratio(), reverse.periods()), (ratio(160, 81), -1));
    let mut stack = ratio(1, 1);
    for _ in 0..40 {
        stack = stack.checked_mul(ratio(3, 2)).unwrap();
    }
    assert_eq!(stack, ratio(12_157_665_459_056_928_801, 1_099_511_627_776));
    assert_eq!(
        stack.checked_mul(ratio(3, 2)),
        Err(RatioError::RatioOverflow)
    );
}
