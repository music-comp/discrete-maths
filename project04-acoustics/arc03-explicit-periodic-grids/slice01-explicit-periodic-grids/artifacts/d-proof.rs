//! Independent public periodic-grid check. No private implementation calls.
use music_comp_discrete_maths::logarithmic::{EqualDivision, PeriodicGrid};
fn main() {
    let mut queries = 0;
    for (p, rs) in [
        (2., &[1., 1.5][..]),
        (3., &[1., 1.01, 1.25, 1.6, 2.8]),
        (1.75, &[1.]),
        (4., &[1., 1.75, 2., 3.]),
    ] {
        let g = PeriodicGrid::new(100., p, rs).unwrap();
        assert_eq!(g.degree_count(), rs.len());
        let mut table = Vec::new();
        for k in -9i32..=9 {
            for (i, r) in rs.iter().enumerate() {
                let x = 100. * r * p.powi(k);
                let j = k * rs.len() as i32 + i as i32;
                assert!((g.value(j).unwrap() / x - 1.).abs() < 1e-12);
                table.push((x, j, k, i));
            }
        }
        for step in -2304..=2304 {
            let x = 100. * p.powf(step as f64 / 300.);
            let mut ranked = table.clone();
            ranked.sort_by(|a, b| (x / a.0).log2().abs().total_cmp(&(x / b.0).log2().abs()));
            let (y, j, k, i) = ranked[0];
            if ((x / y).log2().abs() - (x / ranked[1].0).log2().abs()).abs() < 1e-12 {
                continue;
            }
            let hit = g.nearest(x).unwrap();
            assert_eq!((hit.index(), hit.period_index(), hit.degree()), (j, k, i));
            assert!((hit.value() / y - 1.).abs() < 1e-12);
            assert!((hit.log2_error() - (x / y).log2()).abs() * 1200. < 1e-8);
            queries += 1;
        }
    }
    let mut ties = 0;
    for exponent in (-960..=960).step_by(12) {
        let anchor = 2f64.powi(exponent);
        let grid = PeriodicGrid::new(anchor, 16., &[1., 4.]).unwrap();
        for i in -3..=3 {
            let mid = anchor * 4f64.powi(i) * 2.;
            for (x, expected) in [(mid.next_down(), i), (mid, i), (mid.next_up(), i + 1)] {
                assert_eq!(grid.nearest(x).unwrap().index(), expected);
                ties += 1;
            }
        }
    }
    let p = 1. + 1e-9;
    let g = PeriodicGrid::new(1., p, &[1.]).unwrap();
    let d = EqualDivision::new(1., p, 1).unwrap();
    for j in [i32::MIN, -1_000_000_000, 0, 1_000_000_000, i32::MAX] {
        let expected = d.value(j).unwrap();
        let actual = g.value(j).unwrap();
        assert!(
            (actual / expected - 1.).abs() < 1e-12,
            "{j}: {actual} vs {expected}"
        );
        assert_eq!(g.nearest(expected).unwrap().index(), j);
    }
    for j in [i32::MAX as f64 + 1., i32::MIN as f64 - 1.] {
        assert!(g.nearest(p.powf(j)).is_err());
    }
    println!(
        "{queries} enumerated searches, {ties} exact and adjacent midpoint decisions, compressed-period endpoint agreement and rejection beyond limits passed"
    );
}
