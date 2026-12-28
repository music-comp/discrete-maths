//! Independent public-client witnesses for D2. No private implementation access.
use music_comp_discrete_maths::logarithmic::{log2_ratio, EqualDivision};
use std::cmp::Ordering;

fn power2(exponent: i32) -> f64 {
    assert!((-1074..=1023).contains(&exponent));
    if exponent < -1022 {
        f64::from_bits(1_u64 << (exponent + 1074))
    } else {
        f64::from_bits(((exponent + 1023) as u64) << 52)
    }
}

fn close(got: f64, expected: f64, tolerance: f64) {
    assert!(
        (got - expected).abs() <= tolerance,
        "got {got:e}, expected {expected:e}, tolerance {tolerance:e}"
    );
}

// Deliberately use a fixed full-width binary accumulator rather than the
// provider's exponent-order comparison. Products cover bits -2148..2047.
fn product_bits(a: f64, b: f64) -> [u64; 66] {
    fn parts(x: f64) -> (u64, i32) {
        let bits = x.to_bits();
        let exponent = ((bits >> 52) & 2047) as i32;
        let fraction = bits & ((1_u64 << 52) - 1);
        if exponent == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1_u64 << 52), exponent - 1075)
        }
    }
    let (a, ea) = parts(a);
    let (b, eb) = parts(b);
    let product = u128::from(a) * u128::from(b);
    let offset = (ea + eb + 2148) as usize;
    let mut out = [0; 66];
    for bit in 0..106 {
        if product & (1_u128 << bit) != 0 {
            let absolute = offset + bit;
            out[absolute / 64] |= 1_u64 << (absolute % 64);
        }
    }
    out
}

fn midpoint(target: f64, lo: f64, hi: f64) -> Ordering {
    let square = product_bits(target, target);
    let boundary = product_bits(lo, hi);
    square.iter().rev().cmp(boundary.iter().rev())
}

fn s1() {
    let smallest = f64::from_bits(1);
    let mut quantities = vec![
        smallest,
        f64::from_bits(2),
        f64::MIN_POSITIVE,
        1.0,
        100.0,
        145.0,
        440.0,
        f64::MAX,
    ];
    let mut rng = 0xd1a0_78bb_c992_e419_u64;
    for _ in 0..5000 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let bits = (rng & 0x7fff_ffff_ffff_ffff).min(f64::MAX.to_bits()).max(1);
        quantities.push(f64::from_bits(bits));
    }
    for &x in &quantities {
        assert_eq!(log2_ratio(x, x).unwrap(), 0.0);
        let y = x.next_up();
        if y.is_finite() {
            let forward = log2_ratio(y, x).unwrap();
            let backward = log2_ratio(x, y).unwrap();
            assert!(
                forward > 0.0 && backward < 0.0,
                "adjacent sign {x:e} {y:e}: {forward:e} {backward:e}"
            );
            let expected = ((y - x) / x).ln_1p() / std::f64::consts::LN_2;
            close(forward, expected, expected.abs() * 2e-15);
            close(forward, -backward, forward.abs() * 3e-15);
        }
    }
    for pair in quantities.windows(2) {
        let (x, y) = (pair[0], pair[1]);
        let actual = log2_ratio(x, y).unwrap();
        assert!(actual.is_finite());
        assert_eq!(actual.is_sign_positive(), x >= y);
        close(actual, -log2_ratio(y, x).unwrap(), 1e-12);
        close(actual, x.log2() - y.log2(), 6e-13);
    }
    for (a, b, c) in [
        (100.0, 145.0, 200.0),
        (0.125, 3.0, 1024.0),
        (smallest, f64::MIN_POSITIVE, f64::MAX),
    ] {
        close(
            log2_ratio(a, c).unwrap(),
            log2_ratio(a, b).unwrap() + log2_ratio(b, c).unwrap(),
            1e-12,
        );
    }
    for exponent in -900..=900 {
        let scale = power2(exponent);
        close(
            log2_ratio(1.45 * scale, scale).unwrap(),
            1.45_f64.log2(),
            3e-16,
        );
    }
    for bad in [0.0, -0.0, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert!(log2_ratio(bad, 1.0).is_err());
        assert!(log2_ratio(1.0, bad).is_err());
    }
    println!("S1 pass: 5008 identities/adjacencies; 5007 wide inverses; composition, scaling and invalid domains");
}

fn enumerate(grid: &EqualDivision, target: f64, levels: &[(i32, f64)]) {
    let upper = levels.partition_point(|(_, value)| *value < target);
    if upper == 0 || upper == levels.len() {
        return;
    }
    let (lo_index, lo) = levels[upper - 1];
    let (hi_index, hi) = levels[upper];
    let expected = if target == hi || midpoint(target, lo, hi) == Ordering::Greater {
        hi_index
    } else {
        lo_index
    };
    let result = grid.nearest(target).unwrap();
    assert_eq!(
        result.index(),
        expected,
        "target {target:e}, bracket ({lo_index},{lo:e}) ({hi_index},{hi:e})"
    );
    assert_eq!(result.value(), grid.value(expected).unwrap());
    let residual = log2_ratio(target, result.value()).unwrap();
    assert_eq!(result.log2_error(), residual);
}

fn s2_s3() {
    let mut count = 0;
    for (anchor, period, divisions) in [
        (440.0, 2.0, 12),
        (0.125, 2.0, 31),
        (100.0, 3.0, 19),
        (1e-200, 1.5, 17),
        (1e200, 2.7, 31),
    ] {
        let grid = EqualDivision::new(anchor, period, divisions).unwrap();
        let levels: Vec<_> = (-512..=512).map(|i| (i, grid.value(i).unwrap())).collect();
        assert_eq!(grid.value(0).unwrap(), anchor);
        for &(index, value) in &levels {
            let expected = anchor * period.powf(f64::from(index) / f64::from(divisions));
            close(value / expected, 1.0, 3e-14);
            let hit = grid.nearest(value).unwrap();
            assert_eq!(
                hit.index(),
                index,
                "exact hit anchor={anchor:e} period={period} divisions={divisions} i={index}"
            );
            assert_eq!(hit.value(), value);
            assert_eq!(hit.log2_error(), 0.0);
            for target in [value.next_down(), value, value.next_up()] {
                enumerate(&grid, target, &levels);
                count += 1;
            }
        }
        for window in levels.windows(2) {
            let lo = window[0].1;
            let hi = window[1].1;
            // The approximate root chooses witnesses only. Exact product bits decide.
            let middle = lo.sqrt() * hi.sqrt();
            for target in [
                middle.next_down(),
                middle,
                middle.next_up(),
                lo + (hi - lo) * 0.37,
                lo + (hi - lo) * 0.79,
            ] {
                enumerate(&grid, target, &levels);
                count += 1;
            }
        }
    }
    let grid = EqualDivision::new(100.0, 2.0, 1).unwrap();
    assert_eq!(grid.nearest(145.0).unwrap().index(), 1);
    assert_eq!(grid.nearest(145.0).unwrap().value(), 200.0);
    for exponent in [-1074, -1070, -1022, -1000, -500, 0, 500, 1000, 1021] {
        let anchor = power2(exponent);
        let grid = EqualDivision::new(anchor, 4.0, 1).unwrap();
        let middle = anchor * 2.0;
        for (target, expected) in [(middle.next_down(), 0), (middle, 0), (middle.next_up(), 1)] {
            let result = grid.nearest(target).unwrap();
            assert_eq!(
                result.index(),
                expected,
                "scaled midpoint exponent={exponent} target={target:e}"
            );
        }
    }
    let grid = EqualDivision::new(1.0, 2.0, 12).unwrap();
    for exponent in -1022..=1023 {
        let target = power2(exponent);
        let result = grid.nearest(target).unwrap();
        assert_eq!(result.index(), exponent * 12);
        assert_eq!(result.value(), target);
    }
    // Finite extremes are valid exact hits even though an adjacent value fails.
    for anchor in [f64::from_bits(1), f64::MAX] {
        let grid = EqualDivision::new(anchor, 2.0, 1).unwrap();
        let hit = grid.nearest(anchor).unwrap();
        assert_eq!(hit.index(), 0);
        assert_eq!(hit.value(), anchor);
    }
    for (anchor, index) in [(f64::MIN_POSITIVE, 1000), (f64::MAX, -1000)] {
        let grid = EqualDivision::new(anchor, 3.0, 1).unwrap();
        let value = grid.value(index).unwrap();
        assert!(value.is_finite() && value > 0.0);
        close(
            log2_ratio(value, anchor).unwrap(),
            f64::from(index) * 3_f64.log2(),
            5e-13,
        );
        assert_eq!(grid.nearest(value).unwrap().index(), index);
    }
    let narrow = EqualDivision::new(1.0, 2.0, u32::MAX).unwrap();
    for index in [i32::MIN, i32::MAX] {
        let value = narrow.value(index).unwrap();
        assert_eq!(narrow.nearest(value).unwrap().index(), index);
    }
    println!("S2/S3 pass: {count} enumerated witnesses across five grids; all ordinary finite octave registers; exact/scaled ties and extremes");
}

fn s4() {
    for bad in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert!(EqualDivision::new(bad, 2.0, 12).is_err());
    }
    for bad in [0.0, -1.0, 1.0, f64::INFINITY, f64::NAN] {
        assert!(EqualDivision::new(1.0, bad, 12).is_err());
    }
    assert!(EqualDivision::new(1.0, 2.0, 0).is_err());
    let grid = EqualDivision::new(440.0, 2.0, 12).unwrap();
    for bad in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert!(grid.nearest(bad).is_err());
    }
    for index in [i32::MIN, i32::MAX] {
        assert!(grid.value(index).is_err());
    }
    let tiny_period = EqualDivision::new(1.0, 1.0_f64.next_up(), u32::MAX);
    if let Ok(grid) = tiny_period {
        assert!(
            grid.nearest(1.0).is_err(),
            "coincident levels require an explicit operation error"
        );
    }
    println!("S4 pass: typed domain/range/precision rejection and bounded extreme signed indices");
}

fn main() {
    s1();
    s2_s3();
    s4();
    println!("Independent D2 public oracle passed");
}
