//! External test of the packaged graph API. Standard library plus the provider.
use music_comp_discrete_maths::graph::{Graph, GraphError};
use std::collections::BTreeMap;
fn main() {
    let mut graphs = 0;
    let mut pairs = 0;
    for n in 0usize..=5 {
        let domain: Vec<_> = (0..n)
            .flat_map(|x| (x + 1..n).map(move |y| (x, y)))
            .collect();
        for mask in 0..1usize << domain.len() {
            graphs += 1;
            let edges: Vec<_> = domain
                .iter()
                .enumerate()
                .filter_map(|(i, &edge)| (mask & (1 << i) != 0).then_some(edge))
                .collect();
            let mut raw = edges.clone();
            raw.extend(edges.iter().rev().map(|&(a, b)| (b, a)));
            raw.reverse();
            let g = Graph::new(n, &raw).unwrap();
            let mut called = Vec::new();
            let other = Graph::from_predicate(n, |a, b| {
                called.push((a, b));
                edges.contains(&(a, b))
            });
            assert_eq!(called, domain);
            assert_eq!(g.vertex_count(), n);
            assert_eq!(g.edge_count(), edges.len());
            assert_eq!(g.edges().collect::<Vec<_>>(), edges);
            assert_eq!(other.edges().collect::<Vec<_>>(), edges);
            let mut arcs = raw.clone();
            arcs.sort();
            assert_eq!(g.arcs().collect::<Vec<_>>(), arcs);
            let mut d = vec![vec![n; n]; n];
            let mut hist = BTreeMap::new();
            for s in 0..n {
                d[s][s] = 0;
                let ns: Vec<_> = arcs
                    .iter()
                    .filter_map(|&(a, b)| (s == a).then_some(b))
                    .collect();
                assert_eq!(g.neighbors(s), Some(ns.as_slice()));
                assert_eq!(g.degree(s), Some(ns.len()));
                *hist.entry(ns.len()).or_insert(0) += 1;
                let mut walks = Vec::new();
                for &v in &ns {
                    d[s][v] = 1;
                    for &(x, y) in &arcs {
                        if x == v {
                            walks.push([s, v, y]);
                        }
                    }
                }
                assert_eq!(g.two_step_walks(s).unwrap().collect::<Vec<_>>(), walks);
            }
            assert_eq!(g.degree_distribution(), hist);
            assert!(
                g.neighbors(n).is_none() && g.two_step_walks(n).is_none() && g.degree(n).is_none()
            );
            for k in 0..n {
                for i in 0..n {
                    for j in 0..n {
                        d[i][j] = d[i][j].min(d[i][k] + d[k][j]);
                    }
                }
            }
            assert_eq!(g.is_connected(), d.iter().flatten().all(|&x| x < n));
            let ecc: Vec<_> = d
                .iter()
                .map(|v| v.iter().copied().filter(|&x| x < n).max().unwrap())
                .collect();
            assert_eq!(g.diameter(), ecc.iter().copied().max().unwrap_or(0));
            assert_eq!(
                g.center(),
                (0..n)
                    .filter(|&i| Some(&ecc[i]) == ecc.iter().min())
                    .collect::<Vec<_>>()
            );
            let mut scores = vec![0.; n];
            for s in 0..n {
                assert_eq!(g.eccentricity(s).unwrap(), ecc[s]);
                let rows = g.distances_and_counts_from(s).unwrap();
                assert_eq!(g.distances_from(s).unwrap(), rows.distances);
                // Powers of the adjacency matrix count walks. At the first possible
                // length every walk is simple, so no path-search code is needed here.
                let mut powers = vec![vec![0u64; n]; n];
                powers[0][s] = 1;
                for l in 1..n {
                    for &(u, v) in &arcs {
                        powers[l][v] += powers[l - 1][u];
                    }
                }
                for t in 0..n {
                    pairs += 1;
                    let ds = (d[s][t] < n).then_some(d[s][t]);
                    let count = ds.map_or(0, |l| powers[l][t]);
                    assert_eq!(rows.distances[t], ds);
                    assert_eq!(g.distance(s, t).unwrap(), ds);
                    assert_eq!(rows.counts[t], count);
                    let paths = g.shortest_paths(s, t).unwrap();
                    assert_eq!(paths.len() as u64, count);
                    let mut through = vec![0usize; n];
                    for path in &paths {
                        assert_eq!(
                            (path[0], *path.last().unwrap(), path.len()),
                            (s, t, d[s][t] + 1)
                        );
                        assert!(path.windows(2).all(|p| arcs.contains(&(p[0], p[1]))));
                        for &v in path.iter().skip(1).take(d[s][t].saturating_sub(1)) {
                            through[v] += 1;
                        }
                    }
                    let mut sorted = paths;
                    sorted.sort();
                    sorted.dedup();
                    assert_eq!(sorted.len() as u64, count);
                    assert_eq!(
                        g.passing_points(s, t).unwrap(),
                        (0..n).filter(|&v| through[v] > 0).collect::<Vec<_>>()
                    );
                    if count > 0 {
                        for v in 0..n {
                            scores[v] += through[v] as f64 / count as f64;
                        }
                    }
                }
            }
            let got = g.betweenness_centrality().unwrap();
            assert_eq!(got.len(), n);
            for i in 0..n {
                let expected = if n > 2 {
                    scores[i] / ((n - 1) * (n - 2)) as f64
                } else {
                    0.0
                };
                assert!((got[i] - expected).abs() < 1e-12);
            }
        }
    }
    let g = Graph::new(6, &[(0, 2), (0, 4), (2, 5), (4, 1), (5, 3), (1, 3)]).unwrap();
    assert_eq!(
        g.shortest_paths(0, 3).unwrap(),
        [vec![0, 2, 5, 3], vec![0, 4, 1, 3]]
    );
    assert!(matches!(
        g.distance(7, 8),
        Err(GraphError::VertexOutOfRange { vertex: 7, .. })
    ));
    let line = Graph::new(301, &(0..300).map(|i| (i, i + 1)).collect::<Vec<_>>()).unwrap();
    assert_eq!(line.distance(0, 300).unwrap(), Some(300));
    assert_eq!(line.shortest_paths(0, 300).unwrap()[0].len(), 301);
    let mut edges = vec![(0, 1), (0, 2)];
    for i in 1..65 {
        for a in 2 * i - 1..=2 * i {
            for b in 2 * i + 1..=2 * i + 2 {
                edges.push((a, b));
            }
        }
    }
    let large = Graph::new(131, &edges).unwrap();
    assert_eq!(large.distance(0, 130).unwrap(), Some(65));
    assert_eq!(large.shortest_paths(0, 1).unwrap(), [vec![0, 1]]);
    assert!(matches!(
        large.distances_and_counts_from(0),
        Err(GraphError::PathCountOverflow {
            source: 0,
            vertex: 129
        })
    ));
    assert!(matches!(
        large.betweenness_centrality(),
        Err(GraphError::PathCountOverflow {
            source: 0,
            vertex: 129
        })
    ));
    println!("PASS {graphs} labelled graphs, {pairs} pairs, BFS tie, 300-edge line and overflow");
}
