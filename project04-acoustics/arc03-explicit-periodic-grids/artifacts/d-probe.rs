// Independent oracle: bounded exhaustive search, not an index rounding formula.
use std::cmp::Ordering;

fn parts(x: f64) -> (u128, i32) {
    assert!(x.is_finite() && x > 0.0);
    let bits = x.to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    if raw == 0 {
        (fraction as u128, -1074)
    } else {
        (((1_u64 << 52) | fraction) as u128, raw - 1075)
    }
}

fn positive_product_cmp(a: f64, b: f64, c: f64, d: f64) -> Ordering {
    let (am, ae) = parts(a);
    let (bm, be) = parts(b);
    let (cm, ce) = parts(c);
    let (dm, de) = parts(d);
    let (left, right) = (am * bm, cm * dm);
    let (le, re) = (ae + be, ce + de);
    let (lb, rb) = (128 - left.leading_zeros(), 128 - right.leading_zeros());
    let rank = (le + lb as i32).cmp(&(re + rb as i32));
    if rank != Ordering::Equal {
        return rank;
    }
    if lb < rb {
        (left << (rb - lb)).cmp(&right)
    } else {
        left.cmp(&(right << (lb - rb)))
    }
}

fn signed_distance(x: f64, y: f64) -> f64 {
    // Normalized mantissas prevent extreme ratio overflow and preserve close inputs.
    let (xm, xe) = parts(x);
    let (ym, ye) = parts(y);
    let shift = xm.ilog2() as i32 - ym.ilog2() as i32;
    let xs = (xm as f64) / 2.0_f64.powi(xm.ilog2() as i32);
    let ys = (ym as f64) / 2.0_f64.powi(ym.ilog2() as i32);
    (xe - ye + shift) as f64 + ((xs - ys) / ys).ln_1p() / std::f64::consts::LN_2
}

fn degree(anchor: f64, period: f64, divisions: u32, j: i64) -> f64 {
    anchor * period.powf(j as f64 / divisions as f64)
}

fn nearest_bounded(
    anchor: f64,
    period: f64,
    divisions: u32,
    x: f64,
    lo: i64,
    hi: i64,
) -> (i64, f64, f64) {
    let mut points = Vec::new();
    for j in lo..=hi {
        let y = degree(anchor, period, divisions, j);
        assert!(y.is_finite() && y > 0.0);
        points.push((j, y));
    }
    assert!(points.first().unwrap().1 < x && points.last().unwrap().1 > x);
    for pair in points.windows(2) {
        let (lower, upper) = (pair[0], pair[1]);
        if x >= lower.1 && x <= upper.1 {
            let chosen = if positive_product_cmp(x, x, lower.1, upper.1) == Ordering::Greater {
                upper
            } else {
                lower
            };
            return (chosen.0, chosen.1, signed_distance(x, chosen.1));
        }
    }
    panic!("target not bracketed");
}

fn next_up(x: f64) -> f64 {
    assert!(x > 0.0);
    f64::from_bits(x.to_bits() + 1)
}
fn next_down(x: f64) -> f64 {
    assert!(x > 0.0);
    f64::from_bits(x.to_bits() - 1)
}
fn close(actual: f64, expected: f64, relative: f64, absolute: f64) {
    assert!(actual.is_finite() && expected.is_finite());
    assert!(
        (actual - expected).abs() <= absolute.max(relative * expected.abs()),
        "{actual:.17e} != {expected:.17e}"
    );
}

use music_comp_discrete_maths::logarithmic::PeriodicGrid;
use music_comp_discrete_maths::logarithmic::{EqualDivision, LogarithmicError, log2_ratio};
use music_comp_discrete_maths::ratio::{PositiveRatio, RatioError, multiples};

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
fn checkpoint_exact_ratios() {
    let ratio = |n, d| PositiveRatio::new(n, d).unwrap();
    let mut count = 0;
    for n in (1..=4096_u32)
        .chain((1..32).flat_map(|bit| {
            let x = 1_u32 << bit;
            [x - 1, x, x + 1]
        }))
        .chain([u32::MAX])
    {
        let answer = PositiveRatio::octave(std::num::NonZeroU32::new(n).unwrap());
        let r = answer.ratio();
        let k = answer.periods();
        assert_eq!(gcd(r.numerator(), r.denominator()), 1);
        assert!(r.numerator() >= r.denominator());
        assert!((r.numerator() as u128) < 2 * (r.denominator() as u128));
        assert_eq!(
            (r.numerator() as u128) * (1_u128 << k),
            (n as u128) * (r.denominator() as u128)
        );
        assert_eq!(ratio(n as u64, 1).reduce(ratio(2, 1)).unwrap(), answer);
        count += 1;
    }
    for (a, b) in [(2_u64, 1_u64), (3, 1), (3, 2), (5, 4), (7, 3)] {
        for n in 1..=48_u64 {
            for d in 1..=31_u64 {
                let reduced = ratio(n, d).reduce(ratio(a, b)).unwrap();
                let r = reduced.ratio();
                let k = reduced.periods();
                assert_eq!(gcd(r.numerator(), r.denominator()), 1);
                assert!(r.numerator() >= r.denominator());
                assert!(
                    (r.numerator() as u128) * (b as u128) < (r.denominator() as u128) * (a as u128)
                );
                let (an, bn) = (
                    (a as u128).pow(k.unsigned_abs() as u32),
                    (b as u128).pow(k.unsigned_abs() as u32),
                );
                let (an, bn) = if k < 0 { (bn, an) } else { (an, bn) };
                assert_eq!(
                    (n as u128) * (r.denominator() as u128) * bn,
                    (d as u128) * (r.numerator() as u128) * an
                );
                count += 1;
            }
        }
    }
    for (n, d, pn, pd, rn, rd, k) in [
        (3, 4, 2, 1, 3, 2, -1),
        (10, 1, 3, 1, 10, 9, 2),
        (6, 1, 2, 1, 3, 2, 2),
        (7, 1, 2, 1, 7, 4, 2),
        (8, 1, 2, 1, 1, 1, 3),
    ] {
        let r = ratio(n, d).reduce(ratio(pn, pd)).unwrap();
        assert_eq!(
            (r.ratio().numerator(), r.ratio().denominator(), r.periods()),
            (rn, rd, k)
        );
    }
    for (n, d) in [(0, 1), (1, 0)] {
        assert_eq!(PositiveRatio::new(n, d), Err(RatioError::ZeroComponent));
    }
    for p in [ratio(1, 1), ratio(1, 2)] {
        assert_eq!(ratio(2, 1).reduce(p), Err(RatioError::InvalidPeriod));
    }
    let m = u64::MAX;
    let p = ratio(m, m - 1);
    assert_eq!(p.reduce(p).unwrap().periods(), 1);
    assert_eq!(ratio(m - 1, m).reduce(p).unwrap().periods(), -1);
    assert_eq!(ratio(2, 1).reduce(p), Err(RatioError::RatioOverflow));
    assert_eq!(ratio(1, 2).reduce(p), Err(RatioError::RatioOverflow));
    for base in [110.0, 0.1, 110.125] {
        for (n, x) in multiples(base, 65_536).unwrap() {
            assert_eq!(x, base * n as f64);
        }
    }
    assert_eq!(multiples(17.25, 1).unwrap().next(), Some((1, 17.25)));
    let mut all = multiples(1.0, u32::MAX).unwrap();
    assert_eq!(all.next(), Some((1, 1.0)));
    assert_eq!(all.next_back(), Some((u32::MAX, u32::MAX as f64)));
    for base in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(multiples(base, 1).is_err());
    }
    assert!(multiples(1.0, 0).is_err());
    assert!(multiples(f64::MAX, 2).is_err());
    println!("checkpoint D1 integer witnesses: {count}, direct and lazy multiples passed");
}

fn explicit_bounded(a: f64, p: f64, rs: &[f64], x: f64) -> (i32, usize, i32, f64) {
    let mut levels = Vec::new();
    for k in -20..=20 {
        for (i, r) in rs.iter().enumerate() {
            levels.push((k * rs.len() as i32 + i as i32, i, k, (a * r) * p.powi(k)));
        }
    }
    assert!(levels[0].3 < x && levels.last().unwrap().3 > x);
    for window in levels.windows(2) {
        let (l, u) = (window[0], window[1]);
        if l.3 <= x && x <= u.3 {
            return if positive_product_cmp(x, x, l.3, u.3) == Ordering::Greater {
                u
            } else {
                l
            };
        }
    }
    panic!("unbracketed explicit target")
}
fn checkpoint_periodic() {
    let mut cases = 0;
    for (a, p, rs) in [
        (100.0, 2.0, vec![1.0, 1.5]),
        (0.125, 4.0, vec![1.0, 2.0]),
        (440.0, 3.0, vec![1.0, 1.25, 1.75, 2.5]),
        (7.0, 1.5, vec![1.0]),
        (81.0, 2.0, vec![1.0, 1.125, 1.25, 1.75]),
    ] {
        let grid = PeriodicGrid::new(a, p, &rs).unwrap();
        for k in -7..=7 {
            for (i, r) in rs.iter().enumerate() {
                let index = k * rs.len() as i32 + i as i32;
                close(grid.value(index).unwrap(), a * r * p.powi(k), 1e-12, 0.0);
                for factor in [0.89, 0.997, 1.0, 1.003, 1.11] {
                    let x = a * r * p.powi(k) * factor;
                    let (j, d, t, y) = explicit_bounded(a, p, &rs, x);
                    let got = grid.nearest(x).unwrap();
                    assert_eq!(
                        (got.index(), got.degree(), got.period_index()),
                        (j, d, t),
                        "a={a} p={p} rs={rs:?} x={x}"
                    );
                    close(got.value(), y, 1e-12, 0.0);
                    close(got.log2_error(), signed_distance(x, y), 0.0, 1e-8 / 1200.0);
                    cases += 1;
                }
            }
        }
    }
    let irregular = PeriodicGrid::new(100.0, 2.0, &[1.0, 1.5]).unwrap();
    for (x, j, d, k, y) in [(76.0, -1, 1, -1, 75.0), (180.0, 2, 0, 1, 200.0)] {
        let n = irregular.nearest(x).unwrap();
        assert_eq!(
            (n.index(), n.degree(), n.period_index(), n.value()),
            (j, d, k, y)
        );
    }
    // Exact represented products at an internal gap and at the period seam.
    for (rs, p, mid, j) in [
        (vec![1.0, 4.0], 16.0, 2.0, 0),
        (vec![1.0, 4.0], 16.0, 8.0, 1),
        (vec![1.0], 4.0, 2.0, 0),
        (vec![1.0, 4.0], 16.0, 0.5, -1),
    ] {
        let g = PeriodicGrid::new(1.0, p, &rs).unwrap();
        for (x, expected) in [(next_down(mid), j), (mid, j), (next_up(mid), j + 1)] {
            assert_eq!(g.nearest(x).unwrap().index(), expected);
            cases += 1;
        }
    }
    for divisions in [1_u32, 2, 12, 31] {
        let rs: Vec<_> = (0..divisions)
            .map(|i| 2_f64.powf(i as f64 / divisions as f64))
            .collect();
        let explicit = PeriodicGrid::new(110.0, 2.0, &rs).unwrap();
        let equal = EqualDivision::new(110.0, 2.0, divisions).unwrap();
        for i in -400..=400 {
            let x = 110.0 * 2_f64.powf(i as f64 / 47.0 + 0.00137);
            let e = equal.nearest(x).unwrap();
            let q = explicit.nearest(x).unwrap();
            assert_eq!(e.index(), q.index());
            close(e.value(), q.value(), 1e-12, 0.0);
            close(e.log2_error(), q.log2_error(), 0.0, 1e-8 / 1200.0);
            cases += 1;
        }
    }
    for rs in [
        vec![],
        vec![0.0],
        vec![1.1],
        vec![1.0, 1.0],
        vec![1.0, 1.5, 1.25],
        vec![1.0, 2.0],
        vec![1.0, f64::NAN],
        vec![1.0, f64::INFINITY],
        vec![1.0, -1.0],
    ] {
        assert!(PeriodicGrid::new(1.0, 2.0, &rs).is_err());
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(PeriodicGrid::new(bad, 2.0, &[1.0]).is_err());
        assert!(irregular.nearest(bad).is_err());
    }
    for p in [0.0, 1.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(PeriodicGrid::new(1.0, p, &[1.0]).is_err());
    }
    let tiny = f64::from_bits(1);
    let binary = PeriodicGrid::new(1.0, 2.0, &[1.0]).unwrap();
    assert_eq!(binary.value(-1074).unwrap(), tiny);
    assert_eq!(binary.nearest(tiny).unwrap().index(), -1074);
    assert!(binary.value(-1075).is_err());
    assert!(binary.value(1024).is_err());
    assert!(binary.value(i32::MIN).is_err());
    assert!(binary.value(i32::MAX).is_err());
    assert_eq!(
        PeriodicGrid::new(f64::MAX, 2.0, &[1.0])
            .unwrap()
            .nearest(f64::MAX)
            .unwrap()
            .index(),
        0
    );
    assert!(
        PeriodicGrid::new(1.0, next_up(1.0), &[1.0])
            .unwrap()
            .nearest(2.0)
            .is_err()
    );
    assert!(
        PeriodicGrid::new(tiny, 2.0, &[1.0, 1.5])
            .unwrap()
            .nearest(2.0 * tiny)
            .is_err()
    );
    // Registration endpoints must not silently clamp winners beyond i32.
    for scale in [2_f64.powi(-1000), f64::MIN_POSITIVE, 2_f64.powi(1000)] {
        let g = PeriodicGrid::new(scale, 16.0, &[1.0, 4.0]).unwrap();
        for (mid, j) in [(2.0 * scale, 0), (8.0 * scale, 1)] {
            for (x, winner) in [(next_down(mid), j), (mid, j), (next_up(mid), j + 1)] {
                assert_eq!(g.nearest(x).unwrap().index(), winner);
            }
        }
    }
    for rs in [vec![1.0], vec![1.0, 1.0 + 2e-10]] {
        let p = 1.0 + 1e-9;
        let dense = PeriodicGrid::new(1.0, p, &rs).unwrap();
        for j in [i32::MIN, -1_000_000_000, 1_000_000_000, i32::MAX] {
            let k = i64::from(j).div_euclid(rs.len() as i64);
            let d = i64::from(j).rem_euclid(rs.len() as i64) as usize;
            let reference = rs[d] * p.powf(k as f64);
            let actual = dense.value(j).unwrap();
            close(actual, reference, 1e-12, 0.0);
            let n = dense.nearest(actual).unwrap();
            assert_eq!((n.index(), n.degree(), n.period_index()), (j, d, k as i32));
        }
        for j in [i64::from(i32::MIN) - 1, i64::from(i32::MAX) + 1] {
            let k = j.div_euclid(rs.len() as i64);
            let d = j.rem_euclid(rs.len() as i64) as usize;
            let target = rs[d] * p.powf(k as f64);
            assert!(matches!(
                dense.nearest(target),
                Err(LogarithmicError::IndexOutOfRange)
            ));
        }
    }
    for (a, k) in [(2_f64.powi(-1000), 1200), (2_f64.powi(1000), -1200)] {
        let g = PeriodicGrid::new(a, 3.0, &[1.0, 2.0]).unwrap();
        let reference = (a * 3_f64.powi(k / 2)) * 3_f64.powi(k / 2);
        close(g.value(k * 2).unwrap(), reference, 1e-12, 0.0);
        assert_eq!(g.nearest(g.value(k * 2).unwrap()).unwrap().index(), k * 2);
    }
    println!(
        "checkpoint D3 explicit oracle passed {cases} queries, degree/negative carry, seam and internal exact ties, malformed inputs and extreme domain; i32 endpoints, virtual-winner rejection and rescued powers passed"
    );
}
fn main() {
    checkpoint_exact_ratios();
    checkpoint_periodic();
    let mut cases = 0;
    for (a, p, m) in [
        (440.0, 2.0, 12),
        (110.0, 2.0, 31),
        (100.0, 3.0, 13),
        (0.125, 1.5, 7),
        (100.0, 2.0, 1),
    ] {
        let grid = EqualDivision::new(a, p, m).unwrap();
        for j in -80..=80 {
            close(
                grid.value(j).unwrap(),
                degree(a, p, m, j.into()),
                1e-12,
                0.0,
            );
        }
        for i in -450..=450 {
            let x = a * p.powf(i as f64 / 100.0);
            let (j, y, e) = nearest_bounded(a, p, m, x, -200, 200);
            let got = grid.nearest(x).unwrap();
            assert_eq!(got.index() as i64, j, "a={a} p={p} m={m} x={x}");
            close(got.value(), y, 1e-12, 0.0);
            close(got.log2_error(), e, 0.0, 1e-8 / 1200.0);
            cases += 1;
        }
    }
    // Exact binary spacings permit an exact oracle at both midpoint neighbours.
    for scale in [f64::MIN_POSITIVE, 0.125, 1.0, 128.0, 2.0_f64.powi(1019)] {
        let grid = EqualDivision::new(scale, 4.0, 1).unwrap();
        let midpoint = 2.0 * scale;
        for (x, j) in [
            (next_down(midpoint), 0),
            (midpoint, 0),
            (next_up(midpoint), 1),
        ] {
            let got = grid.nearest(x).unwrap();
            assert_eq!(got.index(), j, "scaled midpoint {scale:e} {x:e}");
            close(
                got.log2_error(),
                signed_distance(x, got.value()),
                0.0,
                1e-13,
            );
            cases += 1;
        }
    }
    assert_eq!(
        EqualDivision::new(100.0, 2.0, 1)
            .unwrap()
            .nearest(145.0)
            .unwrap()
            .index(),
        1
    );
    // Invariance under exact common binary scaling and period translation.
    for j in -35..=35 {
        let x = 110.0 * 2.0_f64.powf((j as f64 + 0.31) / 12.0);
        let base = EqualDivision::new(110.0, 2.0, 12)
            .unwrap()
            .nearest(x)
            .unwrap();
        let scaled = EqualDivision::new(110.0 * 1024.0, 2.0, 12)
            .unwrap()
            .nearest(x * 1024.0)
            .unwrap();
        let shifted = EqualDivision::new(110.0, 2.0, 12)
            .unwrap()
            .nearest(x * 4.0)
            .unwrap();
        assert_eq!(base.index(), scaled.index());
        assert_eq!(base.index() + 24, shifted.index());
        close(base.log2_error(), scaled.log2_error(), 0.0, 1e-13);
        close(base.log2_error(), shifted.log2_error(), 0.0, 1e-13);
    }
    let tiny = f64::from_bits(1);
    for (x, y) in [
        (tiny, f64::MAX),
        (f64::MAX, tiny),
        (1.0, next_up(1.0)),
        (next_up(1.0), 1.0),
        (tiny, 2.0 * tiny),
        (f64::MAX, next_down(f64::MAX)),
    ] {
        close(log2_ratio(x, y).unwrap(), signed_distance(x, y), 0.0, 5e-13);
        assert_eq!(log2_ratio(x, y).unwrap(), -log2_ratio(y, x).unwrap());
    }
    assert_eq!(log2_ratio(tiny, tiny).unwrap(), 0.0);
    assert!(log2_ratio(next_up(1.0), 1.0).unwrap() > 0.0);
    for (x, y, z) in [
        (7.0, 3.0, 0.25),
        (2.0_f64.powi(800), 1.0, 2.0_f64.powi(-800)),
        (1.0, next_up(1.0), next_up(next_up(1.0))),
    ] {
        close(
            log2_ratio(x, z).unwrap(),
            log2_ratio(x, y).unwrap() + log2_ratio(y, z).unwrap(),
            0.0,
            5e-13,
        );
    }
    close(
        log2_ratio(145.0, 100.0).unwrap(),
        log2_ratio(145.0 * 1024.0, 100.0 * 1024.0).unwrap(),
        0.0,
        1e-15,
    );
    for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(log2_ratio(bad, 1.0).is_err());
        assert!(log2_ratio(1.0, bad).is_err());
        assert!(EqualDivision::new(bad, 2.0, 12).is_err());
        assert!(
            EqualDivision::new(1.0, 2.0, 12)
                .unwrap()
                .nearest(bad)
                .is_err()
        );
    }
    for p in [0.0, 1.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(EqualDivision::new(1.0, p, 12).is_err());
    }
    assert!(EqualDivision::new(1.0, 2.0, 0).is_err());
    let binary = EqualDivision::new(1.0, 2.0, 1).unwrap();
    assert_eq!(binary.value(-1074).unwrap(), tiny);
    assert_eq!(binary.nearest(tiny).unwrap().index(), -1074);
    assert_eq!(binary.value(1023).unwrap(), 2.0_f64.powi(1023));
    assert!(binary.value(-1075).is_err());
    assert!(binary.value(1024).is_err());
    assert!(binary.value(i32::MAX).is_err());
    assert!(binary.value(i32::MIN).is_err());
    assert_eq!(
        EqualDivision::new(f64::MAX, 2.0, 1)
            .unwrap()
            .value(-2098)
            .unwrap(),
        tiny
    );
    assert_eq!(
        EqualDivision::new(tiny, 2.0, 1)
            .unwrap()
            .value(2097)
            .unwrap(),
        2.0_f64.powi(1023)
    );
    assert_eq!(
        EqualDivision::new(f64::MAX, 2.0, 12)
            .unwrap()
            .nearest(f64::MAX)
            .unwrap()
            .index(),
        0
    );
    let anchor = 2.0_f64.powi(-1000);
    let wide = EqualDivision::new(anchor, 3.0, 1).unwrap();
    close(
        wide.value(1200).unwrap(),
        (anchor * 3.0_f64.powi(600)) * 3.0_f64.powi(600),
        1e-12,
        0.0,
    );
    assert_eq!(
        wide.nearest(wide.value(1200).unwrap()).unwrap().index(),
        1200
    );
    let dense = EqualDivision::new(1.0, 2.0, u32::MAX).unwrap();
    for index in [i32::MIN, i32::MAX] {
        assert_eq!(
            dense.nearest(dense.value(index).unwrap()).unwrap().index(),
            index
        );
    }
    let fine = EqualDivision::new(1.0, next_up(1.0), u32::MAX).unwrap();
    assert!(matches!(
        fine.nearest(2.0),
        Err(LogarithmicError::IndexOutOfRange)
    ));
    assert!(matches!(
        fine.nearest(1.0),
        Err(LogarithmicError::UnresolvedLevels)
    ));
    let collapsed = EqualDivision::new(tiny, 2.0, 12).unwrap();
    assert!(matches!(
        collapsed.nearest(2.0 * tiny),
        Err(LogarithmicError::UnresolvedLevels)
    ));
    // D1 continuity, including exact reconstruction rather than floating expectations.
    for (n, x) in multiples(110.0, 1024).unwrap() {
        assert_eq!(x, 110.0 * n as f64);
        let r = PositiveRatio::octave(std::num::NonZeroU32::new(n).unwrap());
        assert_eq!(
            (r.ratio().numerator() as u128) * (1_u128 << r.periods()),
            (n as u128) * (r.ratio().denominator() as u128)
        );
        assert!(r.ratio().numerator() >= r.ratio().denominator());
        assert!(r.ratio().numerator() < 2 * r.ratio().denominator());
    }
    let r = PositiveRatio::new(3, 4)
        .unwrap()
        .reduce(PositiveRatio::new(2, 1).unwrap())
        .unwrap();
    assert_eq!(
        (r.ratio().numerator(), r.ratio().denominator(), r.periods()),
        (3, 2, -1)
    );
    let r = PositiveRatio::new(9, 2)
        .unwrap()
        .reduce(PositiveRatio::new(3, 1).unwrap())
        .unwrap();
    assert_eq!(
        (r.ratio().numerator(), r.ratio().denominator(), r.periods()),
        (3, 2, 1)
    );
    println!(
        "pair02 D2 independent oracle passed: {cases} nearest cases, exact ties, scale/translation, signed/extreme levels, invalid inputs and D1 reconstruction"
    );
}
