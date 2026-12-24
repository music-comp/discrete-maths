use music_comp_discrete_maths::optimisation::{
    AssignmentError, CostOverflow, LayeredPathError, add_cost, positional_l1, rank_assignment,
    top_k_layered_paths,
};

fn permutations(values: &mut [i64], i: usize, visit: &mut impl FnMut(&[i64])) {
    if i == values.len() {
        visit(values);
    } else {
        for j in i..values.len() {
            values.swap(i, j);
            permutations(values, i + 1, visit);
            values.swap(i, j);
        }
    }
}

#[test]
fn assignment_matches_exhaustive_permutations() {
    for n in 0..=4 {
        let population = 3usize.pow(n);
        for a in 0..population {
            let coordinates = |mut code: usize| {
                (0..n)
                    .map(|_| {
                        let value = [-2, 0, 3][code % 3];
                        code /= 3;
                        value
                    })
                    .collect::<Vec<i64>>()
            };
            let from = coordinates(a);
            for b in 0..population {
                let to = coordinates(b);
                let mut best = u64::MAX;
                permutations(&mut to.clone(), 0, &mut |permutation| {
                    let sum = from
                        .iter()
                        .zip(permutation)
                        .map(|(&x, &y)| x.abs_diff(y))
                        .sum();
                    best = best.min(sum);
                });
                let result = rank_assignment(&from, &to).unwrap();
                assert_eq!(result.total_cost(), best, "{from:?} -> {to:?}");
                let mut indices = result.target_indices().to_vec();
                indices.sort_unstable();
                assert_eq!(indices, (0..from.len()).collect::<Vec<_>>());
                let assigned: Vec<_> = result.target_indices().iter().map(|&i| to[i]).collect();
                assert_eq!(positional_l1(&from, &assigned), Ok(best));
            }
        }
    }
}

#[test]
fn assignment_boundaries_and_identity() {
    assert_eq!(positional_l1(&[0, 10], &[9, 1]), Ok(18));
    let result = rank_assignment(&[0, 10], &[9, 1]).unwrap();
    assert_eq!(result.target_indices(), &[1, 0]);
    assert_eq!(result.total_cost(), 2);
    assert_eq!(
        rank_assignment(&[1, 1, 0], &[1, 0, 1])
            .unwrap()
            .target_indices(),
        &[0, 2, 1]
    );
    for result in [
        positional_l1(&[1], &[]).map(|_| ()),
        rank_assignment(&[1], &[]).map(|_| ()),
    ] {
        assert_eq!(
            result,
            Err(AssignmentError::LengthMismatch { from: 1, to: 0 })
        );
    }
    assert_eq!(positional_l1(&[i64::MIN], &[i64::MAX]), Ok(u64::MAX));
    assert_eq!(
        rank_assignment(&[i64::MAX], &[i64::MIN])
            .unwrap()
            .total_cost(),
        u64::MAX
    );
    assert_eq!(
        positional_l1(&[i64::MIN; 2], &[i64::MAX; 2]),
        Err(AssignmentError::CostOverflow)
    );
    assert_eq!(
        rank_assignment(&[i64::MIN; 2], &[i64::MAX; 2]),
        Err(AssignmentError::CostOverflow)
    );
    assert_eq!(add_cost(u64::MAX, 0), Ok(u64::MAX));
    assert_eq!(add_cost(u64::MAX, 1), Err(CostOverflow));
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Route {
    indices: Vec<usize>,
    weights: Vec<u64>,
    cost: u64,
}

fn enumerate(matrix: &[Option<u64>; 8], route: Route, routes: &mut Vec<Route>) {
    let layer = route.indices.len();
    if layer == 3 {
        routes.push(route);
        return;
    }
    let from = *route.indices.last().unwrap();
    for to in 0..2 {
        if let Some(weight) = matrix[(layer - 1) * 4 + from * 2 + to] {
            let mut next = route.clone();
            next.indices.push(to);
            next.weights.push(weight);
            next.cost += weight;
            enumerate(matrix, next, routes);
        }
    }
}

#[test]
fn layered_paths_match_exhaustive_cartesian_oracle() {
    // All 3^8 weighted/missing-edge graphs on three two-candidate layers.
    for mut code in 0..3usize.pow(8) {
        let mut matrix = [None; 8];
        for weight in &mut matrix {
            *weight = [None, Some(0), Some(1)][code % 3];
            code /= 3;
        }
        let mut expected = Vec::new();
        for source in 0..2 {
            enumerate(
                &matrix,
                Route {
                    indices: vec![source],
                    weights: vec![],
                    cost: 0,
                },
                &mut expected,
            );
        }
        expected.sort_by(|a, b| {
            a.cost
                .cmp(&b.cost)
                .then_with(|| a.indices.iter().rev().cmp(b.indices.iter().rev()))
        });
        for k in [0, 1, 2, 8, usize::MAX] {
            let actual: Vec<_> = top_k_layered_paths(&[2, 2, 2], k, |layer, from, to| {
                matrix[(layer - 1) * 4 + from * 2 + to]
            })
            .unwrap()
            .into_iter()
            .map(|path| Route {
                indices: path.indices().to_vec(),
                weights: path.edge_costs().to_vec(),
                cost: path.total_cost(),
            })
            .collect();
            assert_eq!(
                actual,
                expected.iter().take(k).cloned().collect::<Vec<_>>(),
                "k={k}, matrix={matrix:?}"
            );
        }
    }
}

#[test]
fn layered_boundaries_callbacks_and_overflow() {
    let mut calls = Vec::new();
    assert!(
        top_k_layered_paths(&[], 2, |_, _, _| panic!())
            .unwrap()
            .is_empty()
    );
    assert!(
        top_k_layered_paths(&[3, 2], 0, |_, _, _| panic!())
            .unwrap()
            .is_empty()
    );
    let singleton = top_k_layered_paths(&[100_000], 2, |_, _, _| panic!()).unwrap();
    assert_eq!(
        singleton.iter().map(|p| p.indices()).collect::<Vec<_>>(),
        [&[0][..], &[1][..]]
    );
    assert_eq!(
        top_k_layered_paths(&[2], usize::MAX, |_, _, _| panic!())
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        top_k_layered_paths(&[1, 1, 1], usize::MAX, |_, _, _| Some(0))
            .unwrap()
            .len(),
        1
    );
    assert!(
        top_k_layered_paths(&[0, usize::MAX], 2, |_, _, _| panic!())
            .unwrap()
            .is_empty()
    );
    assert!(
        top_k_layered_paths(&[usize::MAX, 0], 2, |_, _, _| panic!())
            .unwrap()
            .is_empty()
    );
    assert!(
        top_k_layered_paths(&[2, 0, 3], 2, |_, _, _| panic!())
            .unwrap()
            .is_empty()
    );
    let paths = top_k_layered_paths(&[3, 2, 1], 8, |layer, from, to| {
        calls.push((layer, from, to));
        if layer == 1 && from == 1 {
            None
        } else {
            Some(0)
        }
    })
    .unwrap();
    assert_eq!(
        calls,
        [
            (1, 0, 0),
            (1, 1, 0),
            (1, 2, 0),
            (1, 0, 1),
            (1, 1, 1),
            (1, 2, 1),
            (2, 0, 0),
            (2, 1, 0)
        ]
    );
    assert_eq!(paths.len(), 4);
    let max = top_k_layered_paths(&[1, 1, 1], 1, |layer, _, _| {
        Some(if layer == 1 { u64::MAX } else { 0 })
    })
    .unwrap();
    assert_eq!(max[0].total_cost(), u64::MAX);
    assert_eq!(max[0].edge_costs(), &[u64::MAX, 0]);
    assert_eq!(
        top_k_layered_paths(&[1, 2, 1], 1, |layer, from, to| {
            Some(match layer {
                1 if to == 1 => u64::MAX,
                2 if from == 1 => 1,
                _ => 0,
            })
        }),
        Err(LayeredPathError::CostOverflow { layer: 2 })
    );
    let extension = |layer, from, _| Some(if layer == 1 { from as u64 } else { u64::MAX });
    assert!(top_k_layered_paths(&[2, 1, 1], 1, extension).is_ok());
    assert_eq!(
        top_k_layered_paths(&[2, 1, 1], 2, extension),
        Err(LayeredPathError::CostOverflow { layer: 2 })
    );
    assert_eq!(
        top_k_layered_paths(&[1, 1, 1, 0], 1, |layer, _, _| {
            Some(if layer == 1 { u64::MAX } else { 1 })
        }),
        Err(LayeredPathError::CostOverflow { layer: 2 })
    );
}

#[test]
fn long_ties_keep_only_requested_histories() {
    let paths = top_k_layered_paths(&[2; 50], 3, |_, _, _| Some(0)).unwrap();
    let first = vec![0; 50];
    let mut second = first.clone();
    second[0] = 1;
    let mut third = first.clone();
    third[1] = 1;
    assert_eq!(
        paths.iter().map(|p| p.indices()).collect::<Vec<_>>(),
        [&first[..], &second[..], &third[..]]
    );
}
