use music_comp_discrete_maths::graph::{Graph, GraphError};
use std::collections::{BTreeMap, VecDeque};

#[test]
fn validation_storage_and_order() {
    let g = Graph::new(6, &[(3, 1), (0, 2), (1, 3), (2, 0), (0, 1)]).unwrap();
    assert_eq!(g.vertex_count(), 6);
    assert_eq!(g.edge_count(), 3);
    assert_eq!(g.neighbors(0), Some([1, 2].as_slice()));
    assert_eq!(g.neighbors(1), Some([0, 3].as_slice()));
    assert_eq!(g.neighbors(5), Some([].as_slice()));
    assert_eq!(g.neighbors(6), None);
    assert_eq!(g.degree(6), None);
    assert_eq!(
        g.degree_distribution(),
        BTreeMap::from([(0, 2), (1, 2), (2, 2)])
    );
    assert_eq!(g.edges().collect::<Vec<_>>(), [(0, 1), (0, 2), (1, 3)]);
    assert_eq!(
        g.arcs().collect::<Vec<_>>(),
        [(0, 1), (0, 2), (1, 0), (1, 3), (2, 0), (3, 1)]
    );
    assert_eq!(
        g.two_step_walks(0).unwrap().collect::<Vec<_>>(),
        [[0, 1, 0], [0, 1, 3], [0, 2, 0]]
    );
    assert!(g.two_step_walks(6).is_none());
    assert!(!g.is_connected());
    assert_eq!(g.clone().neighbors(0), g.neighbors(0));
    assert_eq!(
        Graph::new(2, &[(3, 3)]).unwrap_err(),
        GraphError::VertexOutOfRange {
            vertex: 3,
            vertex_count: 2
        }
    );
    assert_eq!(
        Graph::new(2, &[(1, 3), (0, 0)]).unwrap_err(),
        GraphError::VertexOutOfRange {
            vertex: 3,
            vertex_count: 2
        }
    );
    assert_eq!(
        Graph::new(2, &[(1, 1), (3, 0)]).unwrap_err(),
        GraphError::SelfLoop { vertex: 1 }
    );
    let mut calls = Vec::new();
    let p = Graph::from_predicate(3, |a, b| {
        calls.push((a, b));
        a == 0
    });
    assert_eq!(calls, [(0, 1), (0, 2), (1, 2)]);
    assert_eq!(p.edges().collect::<Vec<_>>(), [(0, 1), (0, 2)]);
    assert_eq!(
        p.distance(4, 5),
        Err(GraphError::VertexOutOfRange {
            vertex: 4,
            vertex_count: 3
        })
    );
    assert_eq!(
        p.distance(0, 5),
        Err(GraphError::VertexOutOfRange {
            vertex: 5,
            vertex_count: 3
        })
    );
    assert!(p.distances_from(3).is_err());
    assert!(p.shortest_paths(0, 3).is_err());
    assert!(p.passing_points(3, 0).is_err());
    assert!(p.eccentricity(3).is_err());
}

#[test]
fn bfs_predecessor_order_is_not_vertex_order() {
    let g = Graph::new(6, &[(0, 2), (0, 4), (2, 5), (4, 1), (5, 3), (1, 3)]).unwrap();
    assert_eq!(
        g.shortest_paths(0, 3).unwrap(),
        [vec![0, 2, 5, 3], vec![0, 4, 1, 3]]
    );
    assert_eq!(g.passing_points(0, 3).unwrap(), [1, 2, 4, 5]);
    assert_eq!(g.distances_and_counts_from(0).unwrap().counts[3], 2);
}

fn legacy_paths(adj: &[Vec<usize>], s: usize, t: usize) -> Vec<Vec<usize>> {
    fn expand(pred: &[Vec<usize>], s: usize, t: usize) -> Vec<Vec<usize>> {
        if s == t {
            return vec![vec![s]];
        }
        let mut paths = Vec::new();
        for &p in &pred[t] {
            for mut path in expand(pred, s, p) {
                path.push(t);
                paths.push(path);
            }
        }
        paths
    }
    let mut dist = vec![usize::MAX; adj.len()];
    let mut pred = vec![Vec::new(); adj.len()];
    let mut queue = VecDeque::from([s]);
    dist[s] = 0;
    while let Some(v) = queue.pop_front() {
        for &w in &adj[v] {
            if dist[w] == usize::MAX {
                dist[w] = dist[v] + 1;
                queue.push_back(w);
            }
            if dist[w] == dist[v] + 1 {
                pred[w].push(v);
            }
        }
    }
    expand(&pred, s, t)
}

fn independent_paths(adj: &[Vec<usize>], s: usize, t: usize) -> Vec<Vec<usize>> {
    fn visit(adj: &[Vec<usize>], t: usize, path: &mut Vec<usize>, paths: &mut Vec<Vec<usize>>) {
        let v = *path.last().unwrap();
        if v == t {
            paths.push(path.clone());
            return;
        }
        for &w in &adj[v] {
            if !path.contains(&w) {
                path.push(w);
                visit(adj, t, path, paths);
                path.pop();
            }
        }
    }
    let mut paths = Vec::new();
    visit(adj, t, &mut vec![s], &mut paths);
    let min = paths.iter().map(Vec::len).min();
    paths.retain(|p| Some(p.len()) == min);
    paths.sort();
    paths
}

// Independent copy of the historical queue/stack arithmetic, used only as
// a bit-level regression witness for floating-point reduction order.
fn legacy_centrality(adj: &[Vec<usize>]) -> Vec<f64> {
    let n = adj.len();
    let mut scores = vec![0.0; n];
    if n < 3 {
        return scores;
    }
    for source in 0..n {
        let mut stack = Vec::new();
        let mut pred = vec![Vec::new(); n];
        let mut sigma = vec![0usize; n];
        let mut dist = vec![-1isize; n];
        let mut queue = VecDeque::from([source]);
        sigma[source] = 1;
        dist[source] = 0;
        while let Some(v) = queue.pop_front() {
            stack.push(v);
            for &w in &adj[v] {
                if dist[w] < 0 {
                    dist[w] = dist[v] + 1;
                    queue.push_back(w);
                }
                if dist[w] == dist[v] + 1 {
                    sigma[w] += sigma[v];
                    pred[w].push(v);
                }
            }
        }
        let mut delta = vec![0.0; n];
        while let Some(w) = stack.pop() {
            for &v in &pred[w] {
                delta[v] += (sigma[v] as f64 / sigma[w] as f64) * (1.0 + delta[w]);
            }
            if w != source {
                scores[w] += delta[w];
            }
        }
    }
    let norm = ((n - 1) * (n - 2)) as f64;
    scores.iter_mut().for_each(|score| *score /= norm);
    scores
}

#[test]
fn exhaustive_simple_graphs_through_five() {
    for n in 0usize..=5 {
        let possible: Vec<_> = (0..n)
            .flat_map(|a| ((a + 1)..n).map(move |b| (a, b)))
            .collect();
        for mask in 0..(1usize << possible.len()) {
            let edges: Vec<_> = possible
                .iter()
                .enumerate()
                .filter_map(|(i, &edge)| ((mask >> i) & 1 == 1).then_some(edge))
                .collect();
            let g = Graph::new(n, &edges).unwrap();
            let mut adj = vec![Vec::new(); n];
            let mut dist = vec![vec![None; n]; n];
            for (i, row) in dist.iter_mut().enumerate() {
                row[i] = Some(0usize);
            }
            for &(a, b) in &edges {
                adj[a].push(b);
                adj[b].push(a);
                dist[a][b] = Some(1);
                dist[b][a] = Some(1);
            }
            for row in &mut adj {
                row.sort();
            }
            for k in 0..n {
                for i in 0..n {
                    for j in 0..n {
                        if let (Some(a), Some(b)) = (dist[i][k], dist[k][j]) {
                            let candidate = a + b;
                            if dist[i][j].is_none_or(|old| candidate < old) {
                                dist[i][j] = Some(candidate);
                            }
                        }
                    }
                }
            }
            let ecc: Vec<_> = dist
                .iter()
                .map(|row| row.iter().flatten().copied().max().unwrap_or(0))
                .collect();
            assert_eq!(g.diameter(), ecc.iter().copied().max().unwrap_or(0));
            assert_eq!(
                g.center(),
                (0..n)
                    .filter(|&i| Some(ecc[i]) == ecc.iter().copied().min())
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                g.is_connected(),
                n == 0 || dist[0].iter().all(Option::is_some)
            );
            let mut centrality = vec![0.0; n];
            for s in 0..n {
                assert_eq!(g.neighbors(s), Some(adj[s].as_slice()));
                assert_eq!(g.degree(s), Some(adj[s].len()));
                let walks: Vec<_> = adj[s]
                    .iter()
                    .flat_map(|&mid| adj[mid].iter().map(move |&end| [s, mid, end]))
                    .collect();
                assert_eq!(g.two_step_walks(s).unwrap().collect::<Vec<_>>(), walks);
                assert_eq!(g.distances_from(s).unwrap(), dist[s]);
                assert_eq!(g.eccentricity(s).unwrap(), ecc[s]);
                let counts = g.distances_and_counts_from(s).unwrap();
                assert_eq!(counts.distances, dist[s]);
                for (t, &target_distance) in dist[s].iter().enumerate() {
                    let common: Vec<_> = (0..n)
                        .filter(|&v| adj[s].contains(&v) && adj[t].contains(&v))
                        .collect();
                    assert_eq!(
                        g.common_neighbors(s, t),
                        Some(common),
                        "n={n} mask={mask} {s},{t}"
                    );
                    let expected = independent_paths(&adj, s, t);
                    let paths = g.shortest_paths(s, t).unwrap();
                    assert_eq!(
                        paths,
                        legacy_paths(&adj, s, t),
                        "n={n} mask={mask} {s}->{t}"
                    );
                    let mut sorted = paths.clone();
                    sorted.sort();
                    assert_eq!(sorted, expected, "n={n} mask={mask} {s}->{t}");
                    assert_eq!(g.distance(s, t).unwrap(), target_distance);
                    assert_eq!(counts.counts[t], expected.len() as u64);
                    let passing = (0..n)
                        .filter(|&v| v != s && v != t && expected.iter().any(|p| p.contains(&v)))
                        .collect::<Vec<_>>();
                    assert_eq!(g.passing_points(s, t).unwrap(), passing);
                    if s < t && n >= 3 && !expected.is_empty() {
                        for v in passing {
                            let through = expected.iter().filter(|p| p.contains(&v)).count();
                            centrality[v] += through as f64
                                / expected.len() as f64
                                / (((n - 1) * (n - 2) / 2) as f64);
                        }
                    }
                }
            }
            let actual_scores = g.betweenness_centrality().unwrap();
            assert_eq!(
                actual_scores
                    .iter()
                    .map(|v| v.to_bits())
                    .collect::<Vec<_>>(),
                legacy_centrality(&adj)
                    .iter()
                    .map(|v| v.to_bits())
                    .collect::<Vec<_>>()
            );
            for (actual, expected) in actual_scores.iter().zip(centrality) {
                assert!(
                    (actual - expected).abs() < 1e-12,
                    "n={n} mask={mask}: {actual} != {expected}"
                );
            }
        }
    }
}

#[test]
fn count_overflow_does_not_block_distance_or_paths() {
    let mut edges = vec![(0, 1), (0, 2)];
    for layer in 1..65 {
        let a = 1 + 2 * (layer - 1);
        let b = a + 2;
        for x in a..a + 2 {
            for y in b..b + 2 {
                edges.push((x, y));
            }
        }
    }
    let g = Graph::new(131, &edges).unwrap();
    assert_eq!(g.distance(0, 1).unwrap(), Some(1));
    assert_eq!(g.shortest_paths(0, 1).unwrap(), [vec![0, 1]]);
    assert!(g.passing_points(0, 1).unwrap().is_empty());
    assert_eq!(
        g.distances_and_counts_from(0).unwrap_err(),
        GraphError::PathCountOverflow {
            source: 0,
            vertex: 129
        }
    );
    assert!(matches!(
        g.betweenness_centrality(),
        Err(GraphError::PathCountOverflow { source: 0, .. })
    ));
}

#[test]
fn empty_singleton_and_disconnected_conventions() {
    let empty = Graph::new(0, &[]).unwrap();
    assert!(empty.is_connected());
    assert_eq!(empty.diameter(), 0);
    assert!(empty.center().is_empty());
    assert!(empty.betweenness_centrality().unwrap().is_empty());
    assert!(empty.distances_from(0).is_err());
    let one = Graph::new(1, &[]).unwrap();
    assert_eq!(one.shortest_paths(0, 0).unwrap(), [vec![0]]);
    assert_eq!(one.distances_and_counts_from(0).unwrap().counts, [1]);
    assert_eq!(one.betweenness_centrality().unwrap(), [0.0]);
    let disconnected = Graph::new(4, &[(0, 1), (1, 2)]).unwrap();
    assert_eq!(disconnected.center(), [3]);
    assert_eq!(disconnected.diameter(), 2);
    assert_eq!(disconnected.distance(0, 3).unwrap(), None);
    assert!(disconnected.shortest_paths(0, 3).unwrap().is_empty());
    assert_eq!(
        disconnected.betweenness_centrality().unwrap(),
        [0.0, 1.0 / 3.0, 0.0, 0.0]
    );
}

#[test]
fn common_neighbors_invalid_and_repeated_edges() {
    let g = Graph::new(5, &[(0, 1), (1, 0), (0, 2), (2, 3), (1, 3), (3, 1)]).unwrap();
    assert_eq!(g.common_neighbors(0, 3), Some(vec![1, 2]));
    assert_eq!(g.common_neighbors(3, 0), Some(vec![1, 2]));
    assert_eq!(g.common_neighbors(0, 0), Some(vec![1, 2]));
    assert_eq!(g.common_neighbors(4, 4), Some(vec![]));
    assert_eq!(g.common_neighbors(0, 4), Some(vec![]));
    assert_eq!(g.common_neighbors(5, 0), None);
    assert_eq!(g.common_neighbors(0, usize::MAX), None);
    assert_eq!(Graph::new(0, &[]).unwrap().common_neighbors(0, 0), None);
}
