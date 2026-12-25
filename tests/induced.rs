use music_comp_discrete_maths::graph::{Graph, GraphError};
use std::collections::VecDeque;

// Independent adjacency-matrix breadth-first oracle, with optional vertex deletion.
fn distances(
    n: usize,
    edges: &[(usize, usize)],
    source: usize,
    removed: Option<usize>,
) -> Vec<Option<usize>> {
    let mut d = vec![None; n];
    if removed == Some(source) {
        return d;
    }
    d[source] = Some(0);
    let mut queue = VecDeque::from([source]);
    while let Some(v) = queue.pop_front() {
        for &(a, b) in edges {
            let next = if a == v {
                b
            } else if b == v {
                a
            } else {
                continue;
            };
            if removed != Some(next) && d[next].is_none() {
                d[next] = d[v].map(|x| x + 1);
                queue.push_back(next);
            }
        }
    }
    d
}

#[test]
fn every_graph_and_induced_subset_through_five_vertices() {
    for n in 0..=5 {
        let possible: Vec<_> = (0..n)
            .flat_map(|a| ((a + 1)..n).map(move |b| (a, b)))
            .collect();
        for mask in 0usize..(1 << possible.len()) {
            let edges: Vec<_> = possible
                .iter()
                .enumerate()
                .filter_map(|(i, &edge)| ((mask >> i) & 1 == 1).then_some(edge))
                .collect();
            let graph = Graph::new(n, &edges).unwrap();
            for a in 0..n {
                let reachable = distances(n, &edges, a, None);
                for (b, &distance) in reachable.iter().enumerate() {
                    let expected = distance.map(|_| {
                        (0..n)
                            .filter(|&v| {
                                v != a && v != b && distances(n, &edges, a, Some(v))[b].is_none()
                            })
                            .collect::<Vec<_>>()
                    });
                    assert_eq!(
                        graph.separators_between(a, b).unwrap(),
                        expected,
                        "{n} {mask} {a} {b}"
                    );
                }
            }
            for subset in 0usize..(1 << n) {
                let parents: Vec<_> = (0..n).filter(|i| (subset >> i) & 1 == 1).collect();
                let input: Vec<_> = parents
                    .iter()
                    .rev()
                    .chain(parents.iter())
                    .copied()
                    .collect();
                let induced = graph.induced_subgraph(&input).unwrap();
                assert_eq!(induced.parent_vertices(), parents);
                assert_eq!(induced.graph().vertex_count(), parents.len());
                for parent in 0..n {
                    assert_eq!(
                        induced.local_index(parent),
                        parents.binary_search(&parent).ok()
                    );
                }
                let local_edges: Vec<_> = edges
                    .iter()
                    .filter_map(|&(a, b)| {
                        Some((
                            parents.binary_search(&a).ok()?,
                            parents.binary_search(&b).ok()?,
                        ))
                    })
                    .collect();
                assert_eq!(induced.graph().edges().collect::<Vec<_>>(), local_edges);
                for a in 0..parents.len() {
                    let expected = distances(parents.len(), &local_edges, a, None);
                    assert_eq!(induced.graph().distances_from(a).unwrap(), expected);
                    for (b, &distance) in expected.iter().enumerate() {
                        let paths = induced.graph().shortest_paths(a, b).unwrap();
                        assert_eq!(paths.is_empty(), distance.is_none());
                        for path in paths {
                            assert_eq!(path.first(), Some(&a));
                            assert_eq!(path.last(), Some(&b));
                            assert_eq!(Some(path.len() - 1), distance);
                            for step in path.windows(2) {
                                assert!(
                                    local_edges
                                        .contains(&(step[0].min(step[1]), step[0].max(step[1])))
                                );
                            }
                        }
                    }
                }
            }
            assert_eq!(graph.edges().collect::<Vec<_>>(), edges);
        }
    }
}

#[test]
fn errors_and_bypasses() {
    let graph = Graph::new(7, &[(0, 1), (1, 2), (0, 3), (3, 4), (4, 2), (1, 5)]).unwrap();
    assert_eq!(graph.separators_between(0, 2).unwrap(), Some(vec![]));
    assert_eq!(graph.separators_between(5, 2).unwrap(), Some(vec![1]));
    assert_eq!(graph.separators_between(2, 5).unwrap(), Some(vec![1]));
    assert_eq!(graph.separators_between(6, 0).unwrap(), None);
    assert_eq!(graph.separators_between(6, 6).unwrap(), Some(vec![]));
    assert_eq!(
        graph.induced_subgraph(&[1, 9, 8]).unwrap_err(),
        GraphError::VertexOutOfRange {
            vertex: 9,
            vertex_count: 7
        }
    );
    assert_eq!(
        graph.separators_between(9, 8).unwrap_err(),
        GraphError::VertexOutOfRange {
            vertex: 9,
            vertex_count: 7
        }
    );
    assert_eq!(
        graph.separators_between(0, 8).unwrap_err(),
        GraphError::VertexOutOfRange {
            vertex: 8,
            vertex_count: 7
        }
    );
    assert_eq!(
        graph.induced_subgraph(&[]).unwrap().graph().vertex_count(),
        0
    );
}
