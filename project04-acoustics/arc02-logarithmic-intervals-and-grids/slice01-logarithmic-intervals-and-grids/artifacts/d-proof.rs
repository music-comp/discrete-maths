//! Coordinator's public-package numerical checks. No implementation imports.
use music_comp_discrete_maths::logarithmic::{log2_ratio, EqualDivision};
fn main() {
    let mut ties = 0;
    for exponent in [-1000, -550, -1, 0, 75, 515, 989] {
        for base in [1., 1.25, 1.375, 1.5, 1.9375] {
            let start = base * 2f64.powi(exponent);
            let scale = EqualDivision::new(start, 4., 1).unwrap();
            for j in -4..5 {
                let lo = start * 4f64.powi(j);
                let mid = lo * 2.;
                assert_eq!(scale.value(j).unwrap(), lo);
                for (x, expected) in [(mid.next_down(), j), (mid, j), (mid.next_up(), j + 1)] {
                    let nearest = scale.nearest(x).unwrap();
                    assert_eq!(nearest.index(), expected, "{start} {x} {expected}");
                    assert_eq!(nearest.value(), if expected == j { lo } else { 4. * lo });
                    assert_eq!(nearest.log2_error().is_sign_positive(), expected == j);
                    ties += 1;
                }
            }
        }
    }
    let mut samples = 0;
    for (p, k) in [(2f64, 12u32), (2., 31), (3., 13), (1.5, 7), (10., 21)] {
        let g = EqualDivision::new(440., p, k).unwrap();
        for step in -1200..=1200 {
            let x = 440. * 2f64.powf(f64::from(step) / 203.);
            let exact = |i: i32| 440. * p.powf(i as f64 / k as f64);
            let cost = |i: i32| (x / exact(i)).log2().abs();
            let best = (-204..=204)
                .min_by(|a, b| cost(*a).total_cmp(&cost(*b)))
                .unwrap();
            let got = g.nearest(x).unwrap();
            assert_eq!(got.index(), best);
            assert!((got.value() / exact(best) - 1.).abs() < 1e-12);
            assert!(((x / exact(best)).log2() - got.log2_error()).abs() < 1e-12);
            assert_eq!(g.nearest(g.value(best).unwrap()).unwrap().index(), best);
            samples += 1;
        }
    }
    let mut tiny = 0;
    for exponent in -1022..1024 {
        let x = 2f64.powi(exponent);
        let h = x.next_up();
        let r = log2_ratio(h, x).unwrap();
        assert!(r > 0.);
        assert!((r - f64::EPSILON * std::f64::consts::LOG2_E).abs() < 1e-29);
        assert!((r + log2_ratio(x, h).unwrap()).abs() < 1e-29);
        tiny += 1;
    }
    for (x, y) in [(f64::MAX, f64::from_bits(1)), (f64::MIN_POSITIVE, f64::MAX)] {
        assert!((log2_ratio(x, y).unwrap() - (x.log2() - y.log2())).abs() < 1e-12);
    }
    println!("{ties} midpoint decisions, {samples} exhaustive nearest searches, {tiny} adjacent-float intervals and extreme ratios passed.");
}
