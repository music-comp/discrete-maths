use music_comp_discrete_maths::{
    fibre::{FibreError, Projection},
    graph::Graph,
    group::Permutation,
    transport::{Connection, SearchError, TransportError},
};

#[test]
fn directed_register_can_revisit_a_global_state() {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)]).unwrap();
    let projection = Projection::new(3, vec![0, 1, 2]).unwrap();
    let id = Permutation::identity(1);
    let connection = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, id.clone()),
            (1, 0, id.clone()),
            (1, 2, id.clone()),
            (2, 1, id.clone()),
            (2, 0, id.clone()),
            (0, 2, id),
        ],
    )
    .unwrap();
    let valid = |_: usize, register: &u8| *register <= 1;
    let advance = |from, register: &u8, to| match (from, to) {
        (0, 1) | (1, 2) => Some(*register),
        (2, 0) => register.checked_add(1),
        _ => None,
    };
    let search = |limit| connection.shortest_lift_by((0, 0), (0, 1), limit, valid, advance);
    assert_eq!(
        search(4).unwrap(),
        Some(vec![(0, 0), (1, 0), (2, 0), (0, 1)])
    );
    assert_eq!(search(3), Err(SearchError::Limit { limit: 3 }));
    assert_eq!(search(usize::MAX).unwrap(), search(4).unwrap());
    assert_eq!(
        connection.shortest_lift_by((0, 0), (0, 1), 3, valid, |_, r, _| Some(*r)),
        Ok(None)
    );
}

#[test]
fn validation_and_budget_order() {
    let graph = Graph::new(2, &[(0, 1)]).unwrap();
    let projection = Projection::new(2, vec![0, 1]).unwrap();
    let id = Permutation::identity(1);
    let connection =
        Connection::new(&graph, &projection, [(0, 1, id.clone()), (1, 0, id)]).unwrap();
    assert_eq!(
        connection.shortest_lift(0, 0, 0),
        Err(SearchError::Limit { limit: 0 })
    );
    assert_eq!(connection.shortest_lift(0, 0, 1), Ok(Some(vec![0])));
    assert_eq!(
        connection.shortest_lift(0, 1, 1),
        Err(SearchError::Limit { limit: 1 })
    );
    assert_eq!(connection.shortest_lift(0, 1, 2), Ok(Some(vec![0, 1])));
    let invalid = SearchError::Transport(TransportError::Fibre(FibreError::InvalidState {
        state: 9,
        state_count: 2,
    }));
    assert_eq!(connection.shortest_lift(0, 9, 0), Err(invalid.clone()));
    assert_eq!(connection.shortest_lift(9, 0, 0), Err(invalid));
    assert_eq!(
        connection.shortest_lift_by((0, 2), (9, 0), 0, |_, n| *n < 2, |_, n, _| Some(*n)),
        Err(SearchError::InvalidPayload { state: 0 })
    );
    assert_eq!(
        connection.shortest_lift_by((0, 0), (1, 2), 0, |_, n| *n < 2, |_, n, _| Some(*n)),
        Err(SearchError::InvalidPayload { state: 1 })
    );
    assert_eq!(
        connection.shortest_lift_by((0, 0), (1, 1), 2, |_, n| *n <= 1, |_, _, _| Some(2)),
        Ok(None)
    );
}

#[test]
fn diamond_stops_before_surplus_siblings() {
    let graph = Graph::new(5, &[(0, 2), (0, 1), (1, 3), (2, 3), (1, 4)]).unwrap();
    let projection = Projection::new(5, vec![0, 1, 2, 3, 4]).unwrap();
    let maps = graph.arcs().map(|(a, b)| (a, b, Permutation::identity(1)));
    let connection = Connection::new(&graph, &projection, maps).unwrap();
    assert_eq!(connection.shortest_lift(0, 3, 4), Ok(Some(vec![0, 1, 3])));
    assert_eq!(
        connection.shortest_lift(0, 3, 3),
        Err(SearchError::Limit { limit: 3 })
    );
    assert_eq!(
        connection.shortest_lift(0, 3, usize::MAX),
        Ok(Some(vec![0, 1, 3]))
    );
    let result = connection.shortest_lift_by(
        (0, ()),
        (1, ()),
        2,
        |_, _| true,
        |from, _, to| {
            assert_eq!((from, to), (0, 1), "surplus sibling evaluated");
            Some(())
        },
    );
    assert_eq!(result, Ok(Some(vec![(0, ()), (1, ())])));
}

#[test]
fn nonconsecutive_ids_and_empty_fibres() {
    let graph = Graph::new(4, &[(0, 1), (2, 3)]).unwrap();
    let projection = Projection::new(4, vec![1, 0, 1, 0]).unwrap();
    let swap = Permutation::new(vec![1, 0]).unwrap();
    let maps = graph.arcs().map(|(a, b)| {
        (
            a,
            b,
            if a < 2 {
                swap.clone()
            } else {
                Permutation::identity(0)
            },
        )
    });
    let connection = Connection::new(&graph, &projection, maps).unwrap();
    assert_eq!(connection.shortest_lift(1, 2, 2), Ok(Some(vec![1, 2])));
    assert_eq!(connection.shortest_lift(1, 0, 2), Ok(None));
    assert_eq!(connection.shortest_lift(1, 3, usize::MAX), Ok(None));
}

#[test]
fn all_small_graphs_match_explicit_all_pairs_oracle() {
    let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    for mask in 0..64 {
        let edges: Vec<_> = pairs
            .iter()
            .enumerate()
            .filter_map(|(i, &pair)| ((mask >> i) & 1 == 1).then_some(pair))
            .collect();
        let graph = Graph::new(4, &edges).unwrap();
        let projection = Projection::new(4, vec![0, 1, 2, 3, 0, 1, 2, 3]).unwrap();
        let swap = |a: usize, b: usize| (a + b) % 2 == 1;
        let maps = graph.arcs().map(|(a, b)| {
            (
                a,
                b,
                if swap(a, b) {
                    Permutation::new(vec![1, 0]).unwrap()
                } else {
                    Permutation::identity(2)
                },
            )
        });
        let connection = Connection::new(&graph, &projection, maps).unwrap();
        // Independent explicit eight-state distance matrix, then greedy
        // reconstruction in ascending base order.
        let mut distances = [[100usize; 8]; 8];
        for (i, row) in distances.iter_mut().enumerate() {
            row[i] = 0;
            for &(a, b) in &edges {
                let base = i % 4;
                let next = if base == a {
                    Some(b)
                } else if base == b {
                    Some(a)
                } else {
                    None
                };
                if let Some(next) = next {
                    let rank = (i / 4) ^ usize::from(swap(base, next));
                    row[next + rank * 4] = 1;
                }
            }
        }
        for k in 0..8 {
            for i in 0..8 {
                for j in 0..8 {
                    distances[i][j] = distances[i][j].min(distances[i][k] + distances[k][j]);
                }
            }
        }
        for start in 0..8 {
            for (goal, _) in distances.iter().enumerate() {
                let expected = if distances[start][goal] == 100 {
                    None
                } else {
                    let mut path = vec![start];
                    let mut current = start;
                    while current != goal {
                        let next = (0..4)
                            .find_map(|base| {
                                let source = current % 4;
                                if !edges.contains(&(source.min(base), source.max(base))) {
                                    return None;
                                }
                                let rank = (current / 4) ^ usize::from(swap(source, base));
                                let next = base + rank * 4;
                                (distances[next][goal] + 1 == distances[current][goal])
                                    .then_some(next)
                            })
                            .unwrap();
                        path.push(next);
                        current = next;
                    }
                    Some(path)
                };
                assert_eq!(
                    connection.shortest_lift(start, goal, 8).unwrap(),
                    expected,
                    "mask {mask}, {start} -> {goal}"
                );
            }
        }
    }
}
