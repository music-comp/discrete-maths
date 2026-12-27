//! Independent Arc06 public-client oracle. Expected paths use explicit labelled
//! adjacency and a std queue, never production search, graph traversal or lift.
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, PartialEq, Eq)]
enum Expected<T> {
    Found(Vec<T>),
    Unreachable,
    Limit,
}

fn oracle<T: Clone + Ord>(
    start: T,
    goal: &T,
    limit: usize,
    next: impl Fn(&T) -> Vec<T>,
) -> Expected<T> {
    if limit == 0 {
        return Expected::Limit;
    }
    let mut parents = BTreeMap::from([(start.clone(), None)]);
    if &start == goal {
        return Expected::Found(vec![start]);
    }
    let mut queue = VecDeque::from([start]);
    while let Some(current) = queue.pop_front() {
        for neighbor in next(&current) {
            if parents.contains_key(&neighbor) {
                continue;
            }
            if parents.len() == limit {
                return Expected::Limit;
            }
            parents.insert(neighbor.clone(), Some(current.clone()));
            if &neighbor == goal {
                let mut path = vec![neighbor];
                while let Some(previous) = parents[path.last().unwrap()].clone() {
                    path.push(previous);
                }
                path.reverse();
                return Expected::Found(path);
            }
            queue.push_back(neighbor);
        }
    }
    Expected::Unreachable
}

fn compare<T: std::fmt::Debug + PartialEq, E: std::fmt::Debug>(
    actual: Result<Option<Vec<T>>, E>,
    expected: Expected<T>,
) {
    match expected {
        Expected::Found(path) => assert_eq!(actual.unwrap(), Some(path)),
        Expected::Unreachable => assert_eq!(actual.unwrap(), None),
        Expected::Limit => assert!(actual.is_err(), "expected limit, got {actual:?}"),
    }
}

fn finite() -> usize {
    let n = 4;
    let pairs: Vec<_> = (0..n)
        .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
        .collect();
    let mut checks = 0;
    // Each potential edge is absent, identity, or swap. 3^6=729 graphs.
    for mut code in 0..3_usize.pow(pairs.len() as u32) {
        let original = code;
        let mut adj = vec![Vec::new(); n];
        let mut edges = Vec::new();
        let mut labels = Vec::new();
        for &(a, b) in &pairs {
            let label = code % 3;
            code /= 3;
            if label != 0 {
                let swap = label - 1;
                edges.push((a, b));
                adj[a].push((b, swap));
                adj[b].push((a, swap));
                let p = Permutation::new(vec![swap, 1 ^ swap]).unwrap();
                labels.push((a, b, p.clone()));
                labels.push((b, a, p));
            }
        }
        for neighbors in &mut adj {
            neighbors.sort_unstable();
        }
        let graph = Graph::new(n, &edges).unwrap();
        // Interleave global IDs across bases, rejecting state=base*degree+rank.
        let projection = Projection::new(n, (0..2 * n).map(|s| s % n).collect()).unwrap();
        let connection = Connection::new(&graph, &projection, labels).unwrap();
        for start in 0..2 * n {
            for goal in 0..2 * n {
                for limit in 0..=2 * n + 1 {
                    let expected = oracle(start, &goal, limit, |&s| {
                        adj[s % n]
                            .iter()
                            .map(|&(v, swap)| ((s / n) ^ swap) * n + v)
                            .collect()
                    });
                    compare(connection.shortest_lift(start, goal, limit), expected);
                    checks += 1;
                }
            }
        }
        assert!(
            connection.shortest_lift(2 * n, 0, 0).is_err(),
            "graph {original}"
        );
        assert!(connection.shortest_lift(0, 2 * n, 0).is_err());
    }
    checks
}

fn augmented() -> usize {
    let graph = Graph::new(4, &[(0, 1), (0, 2), (1, 2)]).unwrap();
    let projection = Projection::new(4, vec![0, 1, 2, 3]).unwrap();
    let labels = [(0, 1), (1, 0), (0, 2), (2, 0), (1, 2), (2, 1)]
        .map(|(a, b)| (a, b, Permutation::identity(1)));
    let connection = Connection::new(&graph, &projection, labels).unwrap();
    let adj: [&[usize]; 4] = [&[1, 2], &[0, 2], &[0, 1], &[]];
    let mut checks = 0;
    for mode in 0..3 {
        let advance = |a: usize, &register: &i32, b: usize| match mode {
            0 => Some(register + 1),
            1 => (b == (a + 1) % 3).then_some(register + 1),
            _ => Some(register + if a < b { 1 } else { -1 }),
        };
        for start in (0..4).flat_map(|s| (0..=3).map(move |r| (s, r))) {
            for goal in (0..4).flat_map(|s| (0..=3).map(move |r| (s, r))) {
                for limit in 0..=17 {
                    let expected = oracle(start, &goal, limit, |&(s, r)| {
                        adj[s]
                            .iter()
                            .filter_map(|&target| {
                                let next = advance(s, &r, target)?;
                                (0..=3).contains(&next).then_some((target, next))
                            })
                            .collect()
                    });
                    compare(
                        connection.shortest_lift_by(
                            start,
                            goal,
                            limit,
                            |_, r| (0..=3).contains(r),
                            advance,
                        ),
                        expected,
                    );
                    checks += 1;
                }
            }
        }
    }
    // Registered loop, despite identical finite endpoints; directional filtering
    // forces the single cycle and full-state keys must retain each register.
    assert_eq!(
        connection
            .shortest_lift_by(
                (0, 0),
                (0, 3),
                4,
                |_, &r| (0..=3).contains(&r),
                |a, &r, b| (b == (a + 1) % 3).then_some(r + 1)
            )
            .unwrap(),
        Some(vec![(0, 0), (1, 1), (2, 2), (0, 3)])
    );
    // Invalid endpoints must be checked before the zero budget and equality.
    assert!(
        connection
            .shortest_lift_by((0, -1), (0, -1), 0, |_, &r| r >= 0, |_, &r, _| Some(r))
            .is_err()
    );
    assert!(
        connection
            .shortest_lift_by((0, 0), (4, 0), 0, |_, _| true, |_, &r, _| Some(r))
            .is_err()
    );
    // Disallow generated register 1, hence no valid outgoing successor.
    assert_eq!(
        connection
            .shortest_lift_by((0, 0), (1, 2), 1, |_, &r| r != 1, |_, &r, _| Some(r + 1))
            .unwrap(),
        None
    );
    // Goal discovery consumes exactly one slot and stops before later siblings.
    assert_eq!(connection.shortest_lift(0, 1, 2).unwrap(), Some(vec![0, 1]));
    // Public bound is Ord, not Hash: a non-Hash register must compile and work.
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct OrdOnly(i32);
    assert_eq!(
        connection
            .shortest_lift_by(
                (0, OrdOnly(0)),
                (1, OrdOnly(1)),
                2,
                |_, _| true,
                |_, r, _| Some(OrdOnly(r.0 + 1))
            )
            .unwrap(),
        Some(vec![(0, OrdOnly(0)), (1, OrdOnly(1))])
    );
    checks
}

fn edge_cases() {
    // Unequal disconnected fibre degrees, non-contiguous IDs and an empty pair.
    let graph = Graph::new(5, &[(0, 1), (3, 4)]).unwrap();
    let projection = Projection::new(5, vec![2, 0, 1, 0, 1]).unwrap();
    let swap = Permutation::new(vec![1, 0]).unwrap();
    let connection = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, swap.clone()),
            (1, 0, swap),
            (3, 4, Permutation::identity(0)),
            (4, 3, Permutation::identity(0)),
        ],
    )
    .unwrap();
    assert_eq!(
        connection.shortest_lift(1, 4, usize::MAX).unwrap(),
        Some(vec![1, 4])
    );
    assert_eq!(connection.shortest_lift(1, 2, usize::MAX).unwrap(), None);
    assert_eq!(connection.shortest_lift(0, 0, 1).unwrap(), Some(vec![0]));
    assert!(connection.shortest_lift(0, 0, 0).is_err());
    let empty_graph = Graph::new(0, &[]).unwrap();
    let empty_projection = Projection::new(0, vec![]).unwrap();
    let empty = Connection::new(&empty_graph, &empty_projection, []).unwrap();
    assert!(empty.shortest_lift(0, 0, usize::MAX).is_err());
}

fn main() {
    edge_cases();
    println!(
        "independent search oracle: {} finite and {} augmented comparisons passed",
        finite(),
        augmented()
    );
}
