use music_comp_discrete_maths::optimisation::{
    add_cost, positional_l1, rank_assignment, top_k_layered_paths,
    AssignmentError, CostOverflow, LayeredPathError,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Path {
    indices: Vec<usize>,
    edges: Vec<u64>,
    total: u64,
}

fn difference(a: i64, b: i64) -> u128 {
    let delta = i128::from(a) - i128::from(b);
    if delta < 0 { (-delta) as u128 } else { delta as u128 }
}

fn vectors(n: usize) -> Vec<Vec<i64>> {
    let mut out = vec![Vec::new()];
    for _ in 0..n {
        out = out.into_iter().flat_map(|prefix| {
            [-2, 0, 3].into_iter().map(move |x| {
                let mut next = prefix.clone();
                next.push(x);
                next
            })
        }).collect();
    }
    out
}

fn permutation_minimum(a: &[i64], b: &[i64]) -> u128 {
    fn visit(a: &[i64], b: &[i64], used: &mut [bool], i: usize, cost: u128, best: &mut u128) {
        if i == a.len() {
            *best = (*best).min(cost);
            return;
        }
        for j in 0..b.len() {
            if !used[j] {
                used[j] = true;
                visit(a, b, used, i + 1, cost + difference(a[i], b[j]), best);
                used[j] = false;
            }
        }
    }
    let mut best = u128::MAX;
    visit(a, b, &mut vec![false; b.len()], 0, 0, &mut best);
    best
}

// Counts preceding coordinates and equal-coordinate positions; no rank sort.
fn rank_mapping(a: &[i64], b: &[i64]) -> Vec<usize> {
    let rank = |values: &[i64], i: usize| {
        (0..values.len()).filter(|&j| values[j] < values[i] || (values[j] == values[i] && j < i)).count()
    };
    (0..a.len()).map(|i| {
        let source_rank = rank(a, i);
        (0..b.len()).find(|&j| rank(b, j) == source_rank).unwrap()
    }).collect()
}

fn position_and_assignment() -> usize {
    let mut checked = 0;
    for n in 0..=4 {
        let values = vectors(n);
        for a in &values {
            for b in &values {
                let positional: u128 = a.iter().zip(b).map(|(&x, &y)| difference(x, y)).sum();
                assert_eq!(positional_l1(a, b).unwrap(), positional as u64, "{a:?} -> {b:?}");
                let actual = rank_assignment(a, b).unwrap();
                assert_eq!(actual.target_indices(), rank_mapping(a, b));
                assert_eq!(u128::from(actual.total_cost()), permutation_minimum(a, b));
                checked += 1;
            }
        }
    }
    assert_eq!(positional_l1(&[i64::MIN], &[i64::MAX]), Ok(u64::MAX));
    assert_eq!(rank_assignment(&[i64::MIN], &[i64::MAX]).unwrap().total_cost(), u64::MAX);
    assert!(matches!(positional_l1(&[i64::MIN, i64::MIN], &[i64::MAX, i64::MAX]), Err(AssignmentError::CostOverflow)));
    assert!(matches!(rank_assignment(&[i64::MIN, i64::MIN], &[i64::MAX, i64::MAX]), Err(AssignmentError::CostOverflow)));
    assert!(matches!(positional_l1(&[i64::MIN, i64::MIN], &[i64::MAX]), Err(AssignmentError::LengthMismatch { from: 2, to: 1 })));
    assert!(matches!(rank_assignment(&[i64::MIN], &[i64::MAX, i64::MAX]), Err(AssignmentError::LengthMismatch { from: 1, to: 2 })));
    assert_eq!(add_cost(u64::MAX, 0), Ok(u64::MAX));
    assert_eq!(add_cost(u64::MAX - 1, 1), Ok(u64::MAX));
    assert_eq!(add_cost(u64::MAX, 1), Err(CostOverflow));
    assert_eq!(rank_assignment(&[1, 1, 0], &[1, 0, 1]).unwrap().target_indices(), &[0, 2, 1]);
    let example = rank_assignment(&[10, 0, 10], &[9, 11, 1]).unwrap();
    assert_eq!(example.target_indices(), &[0, 2, 1]);
    assert_eq!(example.total_cost(), 3);
    assert_eq!(positional_l1(&[10, 0, 10], &[9, 11, 1]), Ok(21));
    checked
}

fn edge_offset(widths: &[usize], layer: usize) -> usize {
    (1..layer).map(|l| widths[l - 1] * widths[l]).sum()
}

fn edge(widths: &[usize], edges: &[Option<u64>], layer: usize, from: usize, to: usize) -> Option<u64> {
    edges[edge_offset(widths, layer) + from * widths[layer] + to]
}

// Independently enumerate complete Cartesian products only in the tiny oracle.
fn cartesian(widths: &[usize], edges: &[Option<u64>], k: usize) -> Vec<Path> {
    if widths.is_empty() || k == 0 {
        return vec![];
    }
    let mut candidates = vec![Vec::new()];
    for &width in widths {
        candidates = candidates.into_iter().flat_map(|prefix| {
            (0..width).map(move |i| {
                let mut next = prefix.clone();
                next.push(i);
                next
            })
        }).collect();
    }
    let mut out = Vec::new();
    for indices in candidates {
        let mut weights = Vec::new();
        let mut total = 0u128;
        let mut valid = true;
        for layer in 1..widths.len() {
            match edge(widths, edges, layer, indices[layer - 1], indices[layer]) {
                Some(cost) => { weights.push(cost); total += u128::from(cost); }
                None => { valid = false; break; }
            }
        }
        if valid {
            assert!(total <= u128::from(u64::MAX));
            out.push(Path { indices, edges: weights, total: total as u64 });
        }
    }
    out.sort_by(|a, b| a.total.cmp(&b.total).then_with(|| a.indices.iter().rev().cmp(b.indices.iter().rev())));
    out.truncate(k);
    out
}

fn actual(widths: &[usize], edges: &[Option<u64>], k: usize) -> Result<Vec<Path>, usize> {
    top_k_layered_paths(widths, k, |layer, from, to| edge(widths, edges, layer, from, to))
        .map(|paths| paths.iter().map(|p| Path {
            indices: p.indices().to_vec(),
            edges: p.edge_costs().to_vec(),
            total: p.total_cost(),
        }).collect())
        .map_err(|error| match error {
            LayeredPathError::CostOverflow { layer } => layer,
        })
}

fn tiny_paths() -> (usize, usize) {
    let mut graphs = 0;
    let mut queries = 0;
    for layers in 0..=3u32 {
        for mut width_code in 0..3usize.pow(layers) {
            let widths: Vec<usize> = (0..layers).map(|_| {
                let value = width_code % 3;
                width_code /= 3;
                value
            }).collect();
            let edge_count: usize = widths.windows(2).map(|pair| pair[0] * pair[1]).sum();
            for mut edge_code in 0..4usize.pow(edge_count as u32) {
                let edges: Vec<Option<u64>> = (0..edge_count).map(|_| {
                    let value = edge_code % 4;
                    edge_code /= 4;
                    if value == 0 { None } else { Some((value - 1) as u64) }
                }).collect();
                for k in [0, 1, 2, 3, 9, usize::MAX] {
                    assert_eq!(actual(&widths, &edges, k).unwrap(), cartesian(&widths, &edges, k),
                        "widths={widths:?}, edges={edges:?}, k={k}");
                    queries += 1;
                }
                graphs += 1;
            }
        }
    }
    (graphs, queries)
}

// Literal legacy stable recurrence, deliberately retaining all incoming
// extensions before a stable cost sort; independent of bounded-heap mechanics.
fn stable_checked(widths: &[usize], edges: &[Option<u64>], k: usize) -> Result<Vec<Path>, usize> {
    if widths.is_empty() || k == 0 { return Ok(vec![]); }
    let mut previous: Vec<Vec<Path>> = (0..widths[0]).map(|i| {
        vec![Path { indices: vec![i], edges: vec![], total: 0 }]
    }).collect();
    for layer in 1..widths.len() {
        let mut current = vec![Vec::new(); widths[layer]];
        for (to, incoming) in current.iter_mut().enumerate() {
            for (from, prefixes) in previous.iter().enumerate() {
                if let Some(weight) = edge(widths, edges, layer, from, to) {
                    for prefix in prefixes {
                        let total = u128::from(prefix.total) + u128::from(weight);
                        if total > u128::from(u64::MAX) { return Err(layer); }
                        let mut next = prefix.clone();
                        next.indices.push(to);
                        next.edges.push(weight);
                        next.total = total as u64;
                        incoming.push(next);
                    }
                }
            }
            incoming.sort_by_key(|p| p.total);
            incoming.truncate(k);
        }
        previous = current;
    }
    let mut out: Vec<Path> = previous.into_iter().flatten().collect();
    out.sort_by_key(|p| p.total);
    out.truncate(k);
    Ok(out)
}

fn boundaries() -> usize {
    let fixtures = [
        (vec![1, 2, 1], vec![Some(0), Some(u64::MAX), Some(0), Some(1)], 1),
        (vec![2, 1, 1], vec![Some(0), Some(1), Some(u64::MAX)], 1),
        (vec![2, 1, 1], vec![Some(0), Some(1), Some(u64::MAX)], 2),
        (vec![1, 1, 1, 0], vec![Some(u64::MAX), Some(1)], 1),
        (vec![1, 1, 1], vec![Some(u64::MAX), Some(0)], 1),
        (vec![2, 1], vec![Some(5), Some(0)], 1),
        (vec![2, 2, 2], vec![Some(0); 8], 3),
        (vec![1, 1, 1], vec![None, Some(u64::MAX)], 1),
    ];
    for (widths, edges, k) in &fixtures {
        assert_eq!(actual(widths, edges, *k), stable_checked(widths, edges, *k));
    }
    assert_eq!(actual(&fixtures[0].0, &fixtures[0].1, 1), Err(2));
    assert_eq!(actual(&fixtures[3].0, &fixtures[3].1, 1), Err(2));
    assert_eq!(actual(&fixtures[6].0, &fixtures[6].1, 3).unwrap().iter().map(|p|p.indices.clone()).collect::<Vec<_>>(),
        vec![vec![0,0,0], vec![1,0,0], vec![0,1,0]]);
    let widths = vec![2; 50];
    let edges = vec![Some(0); 49 * 4];
    let paths = actual(&widths, &edges, 3).unwrap();
    assert_eq!(paths.len(), 3);
    assert_eq!(paths[0].indices, vec![0; 50]);
    let mut second = vec![0; 50]; second[0] = 1;
    let mut third = vec![0; 50]; third[1] = 1;
    assert_eq!(paths[1].indices, second);
    assert_eq!(paths[2].indices, third);
    let widths = vec![1; 128];
    assert_eq!(actual(&widths, &vec![Some(1); 127], usize::MAX).unwrap()[0].total, 127);
    let mut calls = 0;
    assert!(top_k_layered_paths(&[2,2], 0, |_,_,_| { calls += 1; Some(0) }).unwrap().is_empty());
    assert!(top_k_layered_paths(&[], 9, |_,_,_| { calls += 1; Some(0) }).unwrap().is_empty());
    assert_eq!(calls, 0);
    fixtures.len() + 3
}

fn overflow_paths() -> usize {
    let widths = [2, 2, 2];
    let mut queries = 0;
    for mut code in 0..4usize.pow(8) {
        let edges: Vec<Option<u64>> = (0..8).map(|_| {
            let digit = code % 4;
            code /= 4;
            match digit { 0 => None, 1 => Some(0), 2 => Some(u64::MAX), _ => Some(1) }
        }).collect();
        for k in [1, 2, 3, usize::MAX] {
            assert_eq!(actual(&widths, &edges, k), stable_checked(&widths, &edges, k),
                "overflow edges={edges:?}, k={k}");
            queries += 1;
        }
    }
    queries
}

fn main() {
    let assignments = position_and_assignment();
    let (graphs, queries) = tiny_paths();
    let boundaries = boundaries();
    let overflow_queries = overflow_paths();
    println!("assignment_pairs={assignments}, weighted_graphs={graphs}, path_queries={queries}, boundary_groups={boundaries}, overflow_queries={overflow_queries}");
    println!("nonmusical: source=[10, 0, 10], destination=[9, 11, 1], positional=21, assignment=[0, 2, 1], optimal=3");
}
