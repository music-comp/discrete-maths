//! External consumer. Check rank and path laws independently, including losing overflows.
use music_comp_discrete_maths::optimisation::*;
fn brute(a: &[i64], b: &[i64], chosen: u32) -> u128 {
    match a.split_first() {
        None => 0,
        Some((x, rest)) => b
            .iter()
            .enumerate()
            .filter(|(j, _)| chosen & (1 << j) == 0)
            .map(|(j, y)| {
                (i128::from(*x) - i128::from(*y)).unsigned_abs() + brute(rest, b, chosen | (1 << j))
            })
            .min()
            .unwrap(),
    }
}
fn main() {
    let mut pairs = 0;
    for n in 0..=4 {
        let data: Vec<Vec<i64>> = (0..3usize.pow(n))
            .map(|mut value| {
                (0..n)
                    .map(|_| {
                        let x = [-2, 0, 2][value % 3];
                        value /= 3;
                        x
                    })
                    .collect()
            })
            .collect();
        for a in &data {
            for b in &data {
                let p = rank_assignment(a, b).unwrap();
                let fixed = a
                    .iter()
                    .zip(b)
                    .map(|(x, y)| (*x - *y).unsigned_abs())
                    .sum::<u64>();
                assert_eq!(positional_l1(a, b).unwrap(), fixed);
                let rank =
                    |s: &[i64], i: usize| (0..s.len()).filter(|&j| (s[j], j) < (s[i], i)).count();
                let targets: Vec<_> = (0..a.len())
                    .map(|i| (0..b.len()).find(|&j| rank(b, j) == rank(a, i)).unwrap())
                    .collect();
                assert_eq!(p.target_indices(), targets);
                assert_eq!(u128::from(p.total_cost()), brute(a, b, 0));
                pairs += 1;
            }
        }
    }
    assert!(rank_assignment(&[0], &[]).is_err());
    assert!(positional_l1(&[], &[1]).is_err());
    assert_eq!(positional_l1(&[i64::MIN], &[i64::MAX]).unwrap(), u64::MAX);
    assert!(positional_l1(&[i64::MIN, 1], &[i64::MAX, 0]).is_err());
    assert!(rank_assignment(&[i64::MIN, i64::MIN], &[i64::MAX, 0]).is_err());
    assert_eq!(add_cost(u64::MAX - 1, 1).unwrap(), u64::MAX);
    assert!(add_cost(u64::MAX, 1).is_err());
    // All 3^8 weight matrices between three layers of two positions.
    let mut choices = 0;
    for mut code in 0..3usize.pow(8) {
        let weights: [Option<u64>; 8] = std::array::from_fn(|_| {
            let x = [None, Some(0), Some(2)][code % 3];
            code /= 3;
            x
        });
        let mut all = vec![];
        for c in 0..2 {
            for b in 0..2 {
                for a in 0..2 {
                    if let (Some(x), Some(y)) = (weights[2 * a + b], weights[4 + 2 * b + c]) {
                        all.push((x + y, [c, b, a], [x, y]));
                    }
                }
            }
        }
        all.sort_unstable();
        for k in [0, 1, 2, 3, 7, usize::MAX] {
            let paths = top_k_layered_paths(&[2, 2, 2], k, |layer, from, to| {
                weights[4 * (layer - 1) + 2 * from + to]
            })
            .unwrap();
            assert_eq!(paths.len(), all.len().min(k));
            for (p, &(total, [c, b, a], steps)) in paths.iter().zip(&all) {
                assert_eq!(p.indices(), [a, b, c]);
                assert_eq!(p.edge_costs(), steps);
                assert_eq!(p.total_cost(), total);
            }
            choices += 1;
        }
    }
    let one = top_k_layered_paths(&[3], usize::MAX, |_, _, _| panic!()).unwrap();
    assert_eq!(one.len(), 3);
    for (i, p) in one.iter().enumerate() {
        assert_eq!(p.indices(), [i]);
        assert_eq!(p.total_cost(), 0);
        assert!(p.edge_costs().is_empty());
    }
    let hi = top_k_layered_paths(&[1, 1, 1], 1, |i, _, _| {
        Some(if i == 1 { u64::MAX } else { 0 })
    })
    .unwrap();
    assert_eq!(hi[0].total_cost(), u64::MAX);
    for layers in [&[1, 2, 1][..], &[1, 2, 1, 0][..]] {
        let result = top_k_layered_paths(layers, 1, |i, _, to| {
            Some(if i == 1 && to == 1 { u64::MAX } else { 1 })
        });
        assert_eq!(result, Err(LayeredPathError::CostOverflow { layer: 2 }));
    }
    for widths in [[usize::MAX, 0], [0, usize::MAX]] {
        assert!(
            top_k_layered_paths(&widths, 1, |_, _, _| panic!())
                .unwrap()
                .is_empty()
        );
    }
    let many = top_k_layered_paths(&[2; 100], 4, |_, _, _| Some(0)).unwrap();
    assert_eq!(many.len(), 4);
    for (i, p) in many.iter().enumerate() {
        let mut expected = [0usize; 100];
        expected[0] = i % 2;
        expected[1] = i / 2;
        assert_eq!(p.indices(), expected);
    }
    println!(
        "PASS {pairs} assignment pairs, {choices} weighted top-K comparisons, maxima and overflow, 100 tied layers"
    );
}
