use music_comp_discrete_maths::logarithmic::{EqualDivision, LogarithmicError as E, PeriodicGrid};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} != {b}");
}

#[test]
fn construction_is_strict() {
    for anchor in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            PeriodicGrid::new(anchor, 2.0, &[1.0]).unwrap_err(),
            E::InvalidQuantity
        );
    }
    for period in [0.0, 1.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            PeriodicGrid::new(1.0, period, &[1.0]).unwrap_err(),
            E::InvalidPeriod
        );
    }
    for ratios in [
        vec![],
        vec![0.5],
        vec![1.1],
        vec![1.0, 1.0],
        vec![1.0, 1.7, 1.5],
        vec![1.0, 2.0],
        vec![1.0, 3.0],
        vec![1.0, f64::NAN],
        vec![1.0, f64::INFINITY],
        vec![1.0, 0.0],
    ] {
        assert_eq!(
            PeriodicGrid::new(1.0, 2.0, &ratios).unwrap_err(),
            E::InvalidRatios
        );
    }
    assert_eq!(
        PeriodicGrid::new(1.0, 2.0, &[1.0]).unwrap().degree_count(),
        1
    );
}

#[test]
fn registration_and_seams() {
    let grid = PeriodicGrid::new(100.0, 2.0, &[1.0, 1.5]).unwrap();
    assert_eq!(grid.degree_count(), 2);
    for (index, degree, period, value) in [
        (-4, 0, -2, 25.0),
        (-3, 1, -2, 37.5),
        (-2, 0, -1, 50.0),
        (-1, 1, -1, 75.0),
        (0, 0, 0, 100.0),
        (1, 1, 0, 150.0),
        (2, 0, 1, 200.0),
        (3, 1, 1, 300.0),
    ] {
        assert_eq!(grid.value(index), Ok(value));
        let n = grid.nearest(value).unwrap();
        assert_eq!(
            (
                n.index(),
                n.degree(),
                n.period_index(),
                n.value(),
                n.log2_error()
            ),
            (index, degree, period, value, 0.0)
        );
    }
    assert_eq!(grid.nearest(76.0).unwrap().index(), -1);
    assert_eq!(grid.nearest(180.0).unwrap().index(), 2);
}

#[test]
fn exact_internal_and_seam_ties() {
    let grid = PeriodicGrid::new(1.0, 16.0, &[1.0, 4.0]).unwrap();
    for (mid, lower, upper) in [(2.0_f64, 0, 1), (8.0, 1, 2), (0.125, -2, -1), (0.5, -1, 0)] {
        for (target, expected) in [
            (f64::from_bits(mid.to_bits() - 1), lower),
            (mid, lower),
            (f64::from_bits(mid.to_bits() + 1), upper),
        ] {
            assert_eq!(grid.nearest(target).unwrap().index(), expected);
        }
    }
}

#[test]
fn independent_unequal_enumeration() {
    for (anchor, period, ratios) in [
        (100.0, 2.0_f64, vec![1.0, 1.2, 1.5, 1.9]),
        (7.0, 3.0, vec![1.0, 1.1, 2.4]),
        (1.0, 5.0, vec![1.0]),
    ] {
        let grid = PeriodicGrid::new(anchor, period, &ratios).unwrap();
        for step in 1..=800 {
            let target = anchor * f64::from(step) / 100.0;
            let mut best = (f64::INFINITY, 0_i32, 0.0);
            for k in -12..=12 {
                for (degree, ratio) in ratios.iter().enumerate() {
                    let value = anchor * ratio * period.powi(k);
                    let distance = (target / value).ln().abs();
                    if distance < best.0 {
                        best = (distance, k * ratios.len() as i32 + degree as i32, value);
                    }
                }
            }
            let actual = grid.nearest(target).unwrap();
            assert_eq!(actual.index(), best.1, "{anchor} {period} {target}");
            close(actual.value() / best.2, 1.0, 1e-14);
            close(actual.log2_error(), (target / best.2).log2(), 1e-14);
        }
    }
}

#[test]
fn equal_grid_continuity_and_limits() {
    for count in [3, 7, 12] {
        let ratios: Vec<_> = (0..count)
            .map(|i| 2.0_f64.powf(f64::from(i) / f64::from(count)))
            .collect();
        let grid = PeriodicGrid::new(440.0, 2.0, &ratios).unwrap();
        let equal = EqualDivision::new(440.0, 2.0, count as u32).unwrap();
        for i in -100..=100 {
            let target = 440.0 * 2.0_f64.powf((f64::from(i) + 0.17) / f64::from(count));
            let a = grid.nearest(target).unwrap();
            let b = equal.nearest(target).unwrap();
            assert_eq!(a.index(), b.index());
            close(a.value() / b.value(), 1.0, 1e-13);
            close(a.log2_error(), b.log2_error(), 1e-13);
        }
    }
    let low = PeriodicGrid::new(2.0_f64.powi(-1000), 3.0, &[1.0, 2.0]).unwrap();
    let high = PeriodicGrid::new(2.0_f64.powi(1000), 3.0, &[1.0, 2.0]).unwrap();
    for (grid, index) in [(&low, 2401), (&high, -2400)] {
        let value = grid.value(index).unwrap();
        assert!(value.is_finite() && value > 0.0);
        assert_eq!(grid.nearest(value).unwrap().index(), index);
    }
    let grid = PeriodicGrid::new(1.0, 2.0, &[1.0]).unwrap();
    for index in [i32::MIN, i32::MAX] {
        assert_eq!(grid.value(index), Err(E::UnrepresentableValue));
    }
    for target in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(grid.nearest(target), Err(E::InvalidQuantity));
    }
    let collapsed =
        PeriodicGrid::new(1.0, 2.0, &[1.0, f64::from_bits(1.0_f64.to_bits() + 1)]).unwrap();
    let tiny = PeriodicGrid::new(f64::from_bits(1), 2.0, &[1.0, 1.5]).unwrap();
    assert_eq!(tiny.nearest(f64::from_bits(1)), Err(E::UnresolvedLevels));
    assert_eq!(collapsed.nearest(1.0).unwrap().index(), 0);
    let wide = PeriodicGrid::new(f64::MAX, 2.0, &[1.0]).unwrap();
    assert_eq!(wide.nearest(f64::MAX).unwrap().index(), 0);
    assert_eq!(wide.value(1), Err(E::UnrepresentableValue));
}

#[test]
fn nearly_unity_period_retains_large_indices() {
    let period = 1.0 + 1e-9;
    let grid = PeriodicGrid::new(1.0, period, &[1.0]).unwrap();
    let equal = EqualDivision::new(1.0, period, 1).unwrap();
    for index in [i32::MIN, -1_000_000_000, 1_000_000_000, i32::MAX] {
        let value = grid.value(index).unwrap();
        close(value / period.powf(f64::from(index)), 1.0, 2e-15);
        close(value / equal.value(index).unwrap(), 1.0, 2e-15);
        assert_eq!(grid.nearest(value).unwrap().index(), index);
    }
}
