use music_comp_discrete_maths::logarithmic::{EqualDivision, LogarithmicError, log2_ratio};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn signed_distances_cover_the_positive_float_range() {
    let tiny = f64::from_bits(1);
    let next = f64::from_bits(2);
    assert_eq!(log2_ratio(tiny, tiny), Ok(0.0));
    assert_eq!(log2_ratio(next, tiny), Ok(1.0));
    for (a, b) in [
        (f64::from_bits(3), f64::from_bits(2)),
        (f64::from_bits(1.0_f64.to_bits() + 1), 1.0),
        (f64::MAX, f64::from_bits(f64::MAX.to_bits() - 1)),
        (f64::MAX, tiny),
    ] {
        let d = log2_ratio(a, b).unwrap();
        assert!(d > 0.0);
        assert_eq!(log2_ratio(b, a).unwrap(), -d);
    }
    close(log2_ratio(f64::MAX, tiny).unwrap(), 2098.0, 1e-12);
    let ab = log2_ratio(13.0, 7.0).unwrap();
    let bc = log2_ratio(7.0, 3.0).unwrap();
    close(ab + bc, log2_ratio(13.0, 3.0).unwrap(), 1e-15);
    close(log2_ratio(26.0, 14.0).unwrap(), ab, 1e-15);
    for invalid in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            log2_ratio(invalid, 1.0),
            Err(LogarithmicError::InvalidQuantity)
        );
        assert_eq!(
            log2_ratio(1.0, invalid),
            Err(LogarithmicError::InvalidQuantity)
        );
    }
}

#[test]
fn signed_registers_and_period_seams() {
    let grid = EqualDivision::new(440.0, 2.0, 12).unwrap();
    for (index, expected) in [(-24, 110.0), (-12, 220.0), (0, 440.0), (12, 880.0)] {
        assert_eq!(grid.value(index), Ok(expected));
        let nearest = grid.nearest(expected).unwrap();
        assert_eq!(
            (nearest.index(), nearest.value(), nearest.log2_error()),
            (index, expected, 0.0)
        );
    }
    for (anchor, period, count) in [(440.0, 2.0, 31), (100.0, 3.0, 13)] {
        let grid = EqualDivision::new(anchor, period, count).unwrap();
        for index in -100..=100 {
            let expected = anchor * period.powf(f64::from(index) / f64::from(count));
            let value = grid.value(index).unwrap();
            close(value / expected, 1.0, 1e-14);
            assert_eq!(grid.nearest(value).unwrap().index(), index);
        }
    }
    let wide = EqualDivision::new(f64::from_bits(1), 2.0, 1).unwrap();
    assert_eq!(wide.value(1074), Ok(1.0));
    assert_eq!(wide.value(0), Ok(f64::from_bits(1)));
    let high = EqualDivision::new(f64::MAX, 2.0, 1).unwrap();
    assert_eq!(high.nearest(f64::MAX).unwrap().index(), 0);
    assert_eq!(high.value(1), Err(LogarithmicError::UnrepresentableValue));
    assert_eq!(wide.nearest(f64::from_bits(1)).unwrap().index(), 0);
}

#[test]
fn nearest_uses_exact_geometric_boundaries() {
    let grid = EqualDivision::new(100.0, 2.0, 1).unwrap();
    let n = grid.nearest(145.0).unwrap();
    assert_eq!((n.index(), n.value()), (1, 200.0));
    close(n.log2_error(), (145.0_f64 / 200.0).log2(), 1e-15);
    for scale in [1.0, 2.0_f64.powi(-1000), 2.0_f64.powi(1000)] {
        let grid = EqualDivision::new(scale, 4.0, 1).unwrap();
        let midpoint = 2.0 * scale;
        for (target, index) in [
            (f64::from_bits(midpoint.to_bits() - 1), 0),
            (midpoint, 0),
            (f64::from_bits(midpoint.to_bits() + 1), 1),
        ] {
            assert_eq!(grid.nearest(target).unwrap().index(), index);
        }
    }
}

#[test]
fn nearest_matches_independent_finite_enumeration() {
    for (anchor, period, divisions) in [(100.0, 2.0_f64, 12), (17.0, 2.0, 31), (7.0, 3.0, 9)] {
        let grid = EqualDivision::new(anchor, period, divisions).unwrap();
        for step in 1..=399 {
            let target = anchor * (f64::from(step) / 100.0 + 0.01);
            let mut best = (f64::INFINITY, 0, 0.0);
            for index in -256..=256 {
                let value = anchor * period.powf(f64::from(index) / f64::from(divisions));
                let distance = (target / value).log2().abs();
                if distance < best.0 {
                    best = (distance, index, value);
                }
            }
            let actual = grid.nearest(target).unwrap();
            assert_eq!(
                actual.index(),
                best.1,
                "{anchor} {period} {divisions} {target}"
            );
            close(actual.value() / best.2, 1.0, 1e-14);
            close(actual.log2_error(), (target / best.2).log2(), 1e-14);
        }
    }
}

#[test]
fn validation_and_precision_limits_are_explicit() {
    assert_eq!(
        EqualDivision::new(0.0, 2.0, 1).unwrap_err(),
        LogarithmicError::InvalidQuantity
    );
    for period in [0.0, 1.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            EqualDivision::new(1.0, period, 1).unwrap_err(),
            LogarithmicError::InvalidPeriod
        );
    }
    assert_eq!(
        EqualDivision::new(1.0, 2.0, 0).unwrap_err(),
        LogarithmicError::ZeroDivisions
    );
    let grid = EqualDivision::new(1.0, 2.0, 12).unwrap();
    assert_eq!(grid.nearest(0.0), Err(LogarithmicError::InvalidQuantity));
    assert_eq!(
        grid.value(i32::MAX),
        Err(LogarithmicError::UnrepresentableValue)
    );
    assert_eq!(
        grid.value(i32::MIN),
        Err(LogarithmicError::UnrepresentableValue)
    );
    let dense = EqualDivision::new(1.0, f64::from_bits(1.0_f64.to_bits() + 1), u32::MAX).unwrap();
    assert_eq!(dense.value(1), Ok(1.0));
    assert_eq!(dense.nearest(1.0), Err(LogarithmicError::UnresolvedLevels));
    assert_eq!(dense.nearest(2.0), Err(LogarithmicError::IndexOutOfRange));
}

#[test]
fn non_octave_and_extreme_registered_values() {
    let thirds = EqualDivision::new(1.0, 9.0, 2).unwrap();
    assert_eq!(thirds.value(1), Ok(3.0));
    assert_eq!(thirds.value(2), Ok(9.0));
    assert_eq!(thirds.nearest(3.0).unwrap().index(), 1);
    let wide = EqualDivision::new(f64::MIN_POSITIVE, 3.0, 1).unwrap();
    let value = wide.value(1000).unwrap();
    close(
        value / ((f64::MIN_POSITIVE * 3.0_f64.powi(500)) * 3.0_f64.powi(500)),
        1.0,
        1e-12,
    );
    let dense = EqualDivision::new(1.0, 2.0, u32::MAX).unwrap();
    for index in [i32::MIN, i32::MAX] {
        let value = dense.value(index).unwrap();
        assert_eq!(dense.nearest(value).unwrap().index(), index);
    }
    let subnormal = EqualDivision::new(f64::from_bits(1), 4.0, 1).unwrap();
    assert_eq!(subnormal.nearest(f64::from_bits(2)).unwrap().index(), 0);
    assert_eq!(subnormal.nearest(f64::from_bits(3)).unwrap().index(), 1);
    let edo = EqualDivision::new(440.0, 2.0, 12).unwrap();
    for index in [-12000, -6000, 6000, 12000] {
        assert_eq!(
            edo.nearest(edo.value(index).unwrap()).unwrap().index(),
            index
        );
    }
}
