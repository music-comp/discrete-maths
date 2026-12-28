mod d2 {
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

    use music_comp_discrete_maths::logarithmic::{EqualDivision, LogarithmicError, log2_ratio};
    use music_comp_discrete_maths::ratio::{PositiveRatio, multiples};
    pub fn run() {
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
}
// Sol03 independent public-package oracle. D2 continuity is assembled separately.
use music_comp_discrete_maths::logarithmic::{EqualDivision, LogarithmicError, PeriodicGrid};
use std::cmp::Ordering;

fn close(got: f64, want: f64, rel: f64, abs: f64) {
    assert!(got.is_finite() && want.is_finite());
    assert!(
        (got - want).abs() <= abs.max(rel * want.abs()),
        "{got:.17e} != {want:.17e}"
    );
}
fn parts(x: f64) -> (u128, i32) {
    let bits = x.to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1_u64 << 52) - 1);
    if raw == 0 {
        (u128::from(frac), -1074)
    } else {
        (u128::from((1_u64 << 52) | frac), raw - 1075)
    }
}
fn product_cmp(a: f64, b: f64, c: f64, d: f64) -> Ordering {
    let (am, ae) = parts(a);
    let (bm, be) = parts(b);
    let (cm, ce) = parts(c);
    let (dm, de) = parts(d);
    let (l, r) = (am * bm, cm * dm);
    let (lb, rb) = (128 - l.leading_zeros(), 128 - r.leading_zeros());
    let rank = (ae + be + lb as i32).cmp(&(ce + de + rb as i32));
    if rank != Ordering::Equal {
        return rank;
    }
    if lb < rb {
        (l << (rb - lb)).cmp(&r)
    } else {
        l.cmp(&(r << (lb - rb)))
    }
}
fn expected(a: f64, p: f64, rs: &[f64], x: f64) -> (i32, f64) {
    // Explicit enumeration of every degree in 25 periods, independent of query search.
    let mut points = Vec::new();
    for k in -12..=12 {
        for (i, r) in rs.iter().enumerate() {
            points.push((k * rs.len() as i32 + i as i32, a * r * p.powi(k)));
        }
    }
    assert!(points.first().unwrap().1 < x && points.last().unwrap().1 > x);
    for pair in points.windows(2) {
        let (lo, hi) = (pair[0], pair[1]);
        if lo.1 <= x && x <= hi.1 {
            return if product_cmp(x, x, lo.1, hi.1) == Ordering::Greater {
                hi
            } else {
                lo
            };
        }
    }
    panic!("oracle target outside brackets");
}
fn up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}
fn down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}
fn main() {
    d2::run();
    let mut cases = 0;
    for (a, p, rs) in [
        (100.0, 2.0, vec![1.0, 1.5]),
        (73.0, 2.0, vec![1.0, 1.1, 1.7]),
        (0.125, 3.0, vec![1.0, 1.25, 2.75]),
        (440.0, 4.0, vec![1.0]),
        (256.0, 1.5, vec![1.0, 1.4]),
    ] {
        let grid = PeriodicGrid::new(a, p, &rs).unwrap();
        assert_eq!(grid.degree_count(), rs.len());
        for j in -30_i32..=30 {
            let m = rs.len() as i32;
            let value = a * rs[j.rem_euclid(m) as usize] * p.powi(j.div_euclid(m));
            close(grid.value(j).unwrap(), value, 1e-12, 0.0);
            let got = grid.nearest(value).unwrap();
            assert_eq!(got.index(), j);
            assert_eq!(got.degree(), j.rem_euclid(m) as usize);
            assert_eq!(got.period_index(), j.div_euclid(m));
        }
        for j in -650..=650 {
            let x = a * p.powf(f64::from(j) / 100.0);
            let (index, value) = expected(a, p, &rs, x);
            let got = grid.nearest(x).unwrap();
            assert_eq!(got.index(), index, "a={a},p={p},x={x}");
            assert_eq!(
                i64::from(got.index()),
                i64::from(got.period_index()) * rs.len() as i64 + got.degree() as i64
            );
            close(got.value(), value, 1e-12, 0.0);
            close(got.log2_error(), (x / value).log2(), 0.0, 1e-8 / 1200.0);
            cases += 1;
        }
    }
    let irregular = PeriodicGrid::new(100.0, 2.0, &[1.0, 1.5]).unwrap();
    for (x, j, i, k, value) in [(76.0, -1, 1, -1, 75.0), (180.0, 2, 0, 1, 200.0)] {
        let got = irregular.nearest(x).unwrap();
        assert_eq!(
            (got.index(), got.degree(), got.period_index(), got.value()),
            (j, i, k, value)
        );
    }
    // Exact binary internal and period-seam geometric ties, with immediate floats.
    for a in [f64::MIN_POSITIVE, 0.125, 1.0, 128.0, 2.0_f64.powi(1019)] {
        let grid = PeriodicGrid::new(a, 16.0, &[1.0, 4.0]).unwrap();
        for (factor, lower) in [(0.125, -2), (0.5, -1), (2.0, 0), (8.0, 1)] {
            let tie = factor * a;
            for (x, j) in [(down(tie), lower), (tie, lower), (up(tie), lower + 1)] {
                let got = grid.nearest(x).unwrap();
                assert_eq!(got.index(), j, "tie a={a:e} factor={factor} x={x:e}");
                cases += 1;
            }
        }
    }
    for (a, p, m) in [
        (440.0, 2.0_f64, 12_u32),
        (110.0, 2.0, 31),
        (100.0, 3.0, 13),
        (0.125, 1.5, 7),
    ] {
        let ratios: Vec<_> = (0..m)
            .map(|i| p.powf(f64::from(i) / f64::from(m)))
            .collect();
        let explicit = PeriodicGrid::new(a, p, &ratios).unwrap();
        let implicit = EqualDivision::new(a, p, m).unwrap();
        for j in -400..=400 {
            // .271 step offset stays far from midpoint ties and exact levels.
            let x = a * p.powf((f64::from(j) + 0.271) / f64::from(m));
            let e = explicit.nearest(x).unwrap();
            let i = implicit.nearest(x).unwrap();
            assert_eq!(e.index(), i.index());
            close(e.value(), i.value(), 1e-12, 0.0);
            close(e.log2_error(), i.log2_error(), 0.0, 1e-8 / 1200.0);
            cases += 1;
        }
    }
    for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(PeriodicGrid::new(bad, 2.0, &[1.0]).is_err());
        assert!(irregular.nearest(bad).is_err());
    }
    for p in [0.0, 1.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(PeriodicGrid::new(1.0, p, &[1.0]).is_err());
    }
    for rs in [
        vec![],
        vec![1.5],
        vec![0.0],
        vec![1.0, 1.0],
        vec![1.0, 1.5, 1.25],
        vec![1.0, 2.0],
        vec![1.0, f64::NAN],
        vec![1.0, f64::INFINITY],
        vec![1.0, -1.0],
    ] {
        assert!(
            PeriodicGrid::new(1.0, 2.0, &rs).is_err(),
            "invalid ratios {rs:?}"
        );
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
            .value(-2098)
            .unwrap(),
        tiny
    );
    assert_eq!(
        PeriodicGrid::new(tiny, 2.0, &[1.0])
            .unwrap()
            .value(2097)
            .unwrap(),
        2.0_f64.powi(1023)
    );
    let hi = PeriodicGrid::new(f64::MAX, 2.0, &[1.0]).unwrap();
    assert_eq!(hi.nearest(f64::MAX).unwrap().index(), 0);
    let wide = PeriodicGrid::new(2.0_f64.powi(-1000), 3.0, &[1.0, 2.0]).unwrap();
    let value = (2.0_f64.powi(-1000) * 3.0_f64.powi(600)) * 3.0_f64.powi(600) * 2.0;
    close(wide.value(2401).unwrap(), value, 1e-12, 0.0);
    assert_eq!(
        wide.nearest(wide.value(2401).unwrap()).unwrap().index(),
        2401
    );
    let reverse = PeriodicGrid::new(2.0_f64.powi(1000), 3.0, &[1.0, 2.0]).unwrap();
    close(
        reverse.value(-2400).unwrap(),
        (2.0_f64.powi(1000) * 3.0_f64.powi(-600)) * 3.0_f64.powi(-600),
        1e-12,
        0.0,
    );
    let collapse = PeriodicGrid::new(tiny, 2.0, &[1.0, 1.5]).unwrap();
    assert!(matches!(
        collapse.nearest(2.0 * tiny),
        Err(LogarithmicError::UnresolvedLevels)
    ));
    // Nearest must not clamp an answer outside the public index domain.
    let p = 1.00000001;
    let ends = PeriodicGrid::new(1.0, p, &[1.0]).unwrap();
    for j in [i32::MIN, i32::MAX] {
        let x = ends.value(j).unwrap();
        assert_eq!(ends.nearest(x).unwrap().index(), j);
        let beyond = if j < 0 { x / p } else { x * p };
        assert!(matches!(
            ends.nearest(beyond),
            Err(LogarithmicError::IndexOutOfRange)
        ));
    }
    println!(
        "Sol03 D3 independent oracle passed: {cases} nearest decisions plus constructors, signed reconstruction, extreme values, collapsed levels, endpoints and D1-D2 continuity"
    );
}
