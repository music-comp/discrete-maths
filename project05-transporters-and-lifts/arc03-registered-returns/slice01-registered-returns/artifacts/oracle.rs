//! Independent public-client oracle for Project05 Arc03.
//! No arguments, datasets, planning imports, private API, or second BFS queue.
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{
        Connection, IntegerConnection, IntegerLiftError, IntegerMap, SearchError, TransportError,
    },
};
use std::error::Error;

type AnyError = Box<dyn Error>;
type State = (usize, i64);

fn preserved_connection_lifetime<'a>(integer: &IntegerConnection<'a>) -> &'a Connection<'a> {
    integer.connection()
}

// Direct source-indexed maps. State IDs interleave the three base fibres.
const RAW: [(usize, usize, [usize; 3], [i64; 3]); 3] = [
    (0, 1, [1, 0, 2], [2, -1, 3]),
    (1, 2, [1, 2, 0], [-2, 4, 1]),
    (2, 0, [0, 2, 1], [1, -3, 2]),
];

fn raw_step((id, coordinate): State, target: usize) -> State {
    let source = id % 3;
    let rank = id / 3;
    for &(from, to, p, offsets) in &RAW {
        if (source, target) == (from, to) {
            return (target + 3 * p[rank], coordinate + offsets[rank]);
        }
        if (source, target) == (to, from) {
            let old_rank = p.iter().position(|&value| value == rank).unwrap();
            return (target + 3 * old_rank, coordinate - offsets[old_rank]);
        }
    }
    panic!("literal oracle received nonedge");
}

fn raw_trace(start: State, path: &[usize]) -> Vec<State> {
    let mut result = vec![start];
    for &target in path {
        result.push(raw_step(*result.last().unwrap(), target));
    }
    result
}

fn paths(start: usize, depth: usize) -> Vec<Vec<usize>> {
    let mut result = vec![Vec::new()];
    let mut frontier = vec![Vec::new()];
    for _ in 0..depth {
        let mut next = Vec::new();
        for path in frontier {
            let current = path.last().copied().unwrap_or(start);
            for target in 0..3 {
                if target != current {
                    let mut extended = path.clone();
                    extended.push(target);
                    result.push(extended.clone());
                    next.push(extended);
                }
            }
        }
        frontier = next;
    }
    result
}

fn edges() -> Vec<(usize, usize, Permutation)> {
    let mut result = Vec::new();
    for &(from, to, images, _) in &RAW {
        let p = Permutation::new(images.to_vec()).unwrap();
        result.push((from, to, p.clone()));
        result.push((to, from, p.inverse()));
    }
    result
}

fn offsets() -> Vec<(usize, usize, Vec<i64>)> {
    let mut result = Vec::new();
    for &(from, to, p, offsets) in &RAW {
        let mut reverse = vec![0; 3];
        for i in 0..3 {
            reverse[p[i]] = -offsets[i];
        }
        result.push((from, to, offsets.to_vec()));
        result.push((to, from, reverse));
    }
    result
}

fn comparisons_and_coordinates() -> Result<usize, AnyError> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2, 0, 1, 2])?;
    let finite = Connection::new(&graph, &projection, edges())?;
    let integer = IntegerConnection::new(&finite, offsets())?;
    assert!(std::ptr::eq(
        preserved_connection_lifetime(&integer),
        &finite
    ));
    // The old finite callback still sees the lifted GLOBAL target, not its base.
    assert_eq!(
        finite.shortest_lift_by(
            (0, 7usize),
            (4, 8),
            2,
            |_, _| true,
            |source, payload, global_target| {
                assert_eq!((source, *payload, global_target), (0, 7, 4));
                Some(payload + 1)
            }
        )?,
        Some(vec![(0, 7), (4, 8)])
    );
    assert_eq!(finite.shortest_lift(0, 4, 2)?, Some(vec![0, 4]));
    let shifts = vec![vec![4, -2, 1], vec![-1, 3, -4], vec![2, -5, 6]];
    let rebased = integer.rebase(&shifts)?;
    let frames = [
        Permutation::new(vec![1, 2, 0])?,
        Permutation::new(vec![1, 0, 2])?,
        Permutation::new(vec![2, 0, 1])?,
    ];
    let (new_finite, new_offsets) = integer.reframe(&frames)?;
    let reframed = IntegerConnection::new(&new_finite, new_offsets)?;
    let (mixed_finite, mixed_offsets) = rebased.reframe(&frames)?;
    let mixed = IntegerConnection::new(&mixed_finite, mixed_offsets)?;
    let mut checks = 0;
    for base in 0..3 {
        let paths = paths(base, 4);
        for first in &paths {
            let end = first.last().copied().unwrap_or(base);
            for rank in 0..3 {
                for k in [-9, 0, 11] {
                    let start = (base + 3 * rank, k);
                    let expected = raw_trace(start, first);
                    assert_eq!(integer.trace(start, first)?, expected);
                    let shifted_start = (start.0, k - shifts[base][rank]);
                    let rebased_trace = rebased.trace(shifted_start, first)?;
                    let framed_start = (base + 3 * frames[base].images()[rank], k);
                    let framed_trace = reframed.trace(framed_start, first)?;
                    let mixed_start = (framed_start.0, shifted_start.1);
                    let mixed_trace = mixed.trace(mixed_start, first)?;
                    for (index, &(global, coordinate)) in expected.iter().enumerate() {
                        let vertex = global % 3;
                        let old_rank = global / 3;
                        let new_global = vertex + 3 * frames[vertex].images()[old_rank];
                        assert_eq!(
                            rebased_trace[index],
                            (global, coordinate - shifts[vertex][old_rank])
                        );
                        assert_eq!(framed_trace[index], (new_global, coordinate));
                        assert_eq!(
                            mixed_trace[index],
                            (new_global, coordinate - shifts[vertex][old_rank])
                        );
                        checks += 3;
                    }
                    for second in &paths {
                        if second.last().copied().unwrap_or(base) != end {
                            continue;
                        }
                        let arrival_a = *expected.last().unwrap();
                        let arrival_b = *raw_trace(start, second).last().unwrap();
                        let comparison = integer.compare(base, first, second)?;
                        let (actual_rank, actual_k) =
                            comparison.apply(arrival_b.0 / 3, arrival_b.1)?;
                        assert_eq!((end + 3 * actual_rank, actual_k), arrival_a);
                        assert_eq!(
                            comparison.permutation(),
                            &finite.compare(base, first, second)?
                        );
                        let reverse = integer.compare(base, second, first)?;
                        assert_eq!(
                            reverse.apply(actual_rank, actual_k)?,
                            (arrival_b.0 / 3, arrival_b.1)
                        );
                        checks += 3;
                    }
                }
            }
        }
    }
    // Explicit negative control for the tempting source-fibre product B^-1 A.
    let a = integer.walk(0, &[1, 2])?;
    let b = integer.walk(0, &[2])?;
    let right = integer.compare(0, &[1, 2], &[2])?;
    let wrong = b.inverse()?.compose(&a)?;
    assert_ne!(right, wrong);
    let changing_loop = [1, 2, 0];
    let fixing_loop = [1, 2, 0, 1, 2, 0, 1, 2, 0];
    assert_ne!(
        integer.walk(0, &changing_loop)?.offsets(),
        rebased.walk(0, &changing_loop)?.offsets()
    );
    assert_eq!(
        integer.walk(0, &fixing_loop)?,
        rebased.walk(0, &fixing_loop)?
    );
    for path in [&changing_loop[..], &fixing_loop[..]] {
        let old = integer.walk(0, path)?;
        let new = reframed.walk(0, path)?;
        for rank in 0..3 {
            let (target, coordinate) = old.apply(rank, 0)?;
            assert_eq!(
                new.apply(frames[0].images()[rank], 0)?,
                (frames[0].images()[target], coordinate)
            );
        }
    }
    assert_eq!(integer.compare(0, &[], &[])?, IntegerMap::identity(3));
    assert!(matches!(
        integer.compare(0, &[1], &[2]),
        Err(IntegerLiftError::Transport(
            TransportError::JoinMismatch { .. }
        ))
    ));
    assert!(integer.compare(0, &[0], &[2]).is_err());
    assert!(integer.compare(99, &[], &[]).is_err());
    assert!(integer.reframe(&frames[..2]).is_err());
    assert!(
        integer
            .reframe(&[
                Permutation::identity(2),
                frames[1].clone(),
                frames[2].clone()
            ])
            .is_err()
    );
    assert!(integer.rebase(&shifts[..2]).is_err());
    assert!(
        integer
            .rebase(&[vec![0; 2], vec![0; 3], vec![0; 3]])
            .is_err()
    );
    Ok(checks)
}

fn boundary_and_shape_checks() -> Result<(), AnyError> {
    let graph = Graph::new(5, &[(0, 1), (2, 3)])?;
    let projection = Projection::new(5, vec![0, 1, 4])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, Permutation::identity(1)),
            (1, 0, Permutation::identity(1)),
            (2, 3, Permutation::identity(0)),
            (3, 2, Permutation::identity(0)),
        ],
    )?;
    let construct = |c: i64| {
        IntegerConnection::new(
            &finite,
            [
                (0, 1, vec![c]),
                (1, 0, vec![-c]),
                (2, 3, vec![]),
                (3, 2, vec![]),
            ],
        )
    };
    let integer = construct(i64::MAX)?;
    let shifts = vec![vec![i64::MAX], vec![i64::MAX], vec![], vec![], vec![-4]];
    let rebased = integer.rebase(&shifts)?;
    assert_eq!(rebased.edge(0, 1)?.offsets(), [i64::MAX]);
    assert_eq!(rebased.edge(1, 0)?.offsets(), [-i64::MAX]);
    let zero = construct(0)?;
    let equal_min = vec![vec![i64::MIN], vec![i64::MIN], vec![], vec![], vec![0]];
    assert_eq!(zero.rebase(&equal_min)?.edge(0, 1)?.offsets(), [0]);
    let positive_overflow = vec![vec![1], vec![0], vec![], vec![], vec![0]];
    assert!(matches!(
        integer.rebase(&positive_overflow),
        Err(IntegerLiftError::Overflow)
    ));
    let negative_overflow = vec![vec![i64::MIN], vec![1], vec![], vec![], vec![0]];
    assert!(matches!(
        zero.rebase(&negative_overflow),
        Err(IntegerLiftError::Overflow)
    ));
    let inverse_overflow = vec![vec![i64::MIN], vec![0], vec![], vec![], vec![0]];
    assert!(matches!(
        zero.rebase(&inverse_overflow),
        Err(IntegerLiftError::Overflow)
    ));
    let frames = [
        Permutation::identity(1),
        Permutation::identity(1),
        Permutation::identity(0),
        Permutation::identity(0),
        Permutation::identity(1),
    ];
    let (framed, data) = zero.reframe(&frames)?;
    let framed = IntegerConnection::new(&framed, data)?;
    assert_eq!(framed.walk(2, &[3, 2])?, IntegerMap::identity(0));
    assert_eq!(framed.trace((2, -9), &[])?, [(2, -9)]);
    let mut bad = shifts.clone();
    bad[2].push(0);
    assert!(integer.rebase(&bad).is_err());
    bad = shifts.clone();
    bad[4].clear();
    assert!(integer.rebase(&bad).is_err());
    assert_eq!(integer.compare(0, &[1], &[1])?, IntegerMap::identity(1));
    Ok(())
}

fn comparison_failures() -> Result<(), AnyError> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 1, 2])?;
    let finite = Connection::new(
        &graph,
        &projection,
        graph.arcs().map(|(a, b)| (a, b, Permutation::identity(1))),
    )?;
    let construct = |a: i64, b: i64, c: i64| {
        IntegerConnection::new(
            &finite,
            [
                (0, 1, vec![a]),
                (1, 0, vec![-a]),
                (1, 2, vec![b]),
                (2, 1, vec![-b]),
                (0, 2, vec![c]),
                (2, 0, vec![-c]),
            ],
        )
    };
    let prefix = construct(i64::MAX, 1, 0)?;
    assert!(matches!(
        prefix.compare(0, &[1, 2], &[1]),
        Err(IntegerLiftError::Overflow)
    ));
    let composition = construct(i64::MAX, 0, -1)?;
    assert!(matches!(
        composition.compare(0, &[1, 2], &[2]),
        Err(IntegerLiftError::Overflow)
    ));
    let inverse = construct(-i64::MAX, -1, 0)?;
    assert_eq!(inverse.walk(0, &[1, 2])?.offsets(), [i64::MIN]);
    assert!(matches!(
        inverse.compare(0, &[2], &[1, 2]),
        Err(IntegerLiftError::Overflow)
    ));
    assert!(matches!(
        inverse.compare(0, &[1], &[1, 2]),
        Err(IntegerLiftError::Transport(
            TransportError::JoinMismatch { .. }
        ))
    ));
    Ok(())
}

fn search_failures_and_order() -> Result<(), AnyError> {
    let graph = Graph::new(4, &[(0, 1), (0, 2), (1, 3), (2, 3)])?;
    let projection = Projection::new(4, vec![0, 1, 2, 3, 0, 1, 2, 3])?;
    let finite = Connection::new(
        &graph,
        &projection,
        graph.arcs().map(|(a, b)| (a, b, Permutation::identity(2))),
    )?;
    let integer = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![0, 1]),
            (1, 0, vec![0, -1]),
            (0, 2, vec![1, 0]),
            (2, 0, vec![-1, 0]),
            (1, 3, vec![0, 0]),
            (3, 1, vec![0, 0]),
            (2, 3, vec![0, 0]),
            (3, 2, vec![0, 0]),
        ],
    )?;
    let never = |_: State, _: usize| -> bool { panic!("allow called during endpoint validation") };
    assert!(matches!(
        integer.shortest_lift_by((99, 0), (0, 0), 0, |_, _| true, never),
        Err(SearchError::Transport(_))
    ));
    assert_eq!(
        integer.shortest_lift_by((0, -1), (99, 0), 0, |_, k| k >= 0, never),
        Err(SearchError::InvalidPayload { state: 0 })
    );
    assert_eq!(
        integer.shortest_lift_by((0, 0), (1, -1), 0, |_, k| k >= 0, never),
        Err(SearchError::InvalidPayload { state: 1 })
    );
    assert_eq!(
        integer.shortest_lift_by((0, 0), (0, 0), 0, |_, _| true, never),
        Err(SearchError::Limit { limit: 0 })
    );
    assert_eq!(
        integer.shortest_lift_by((0, 0), (0, 0), 1, |_, _| true, never)?,
        Some(vec![(0, 0)])
    );
    // Goal at first sibling succeeds before later overflow or another-rank overflow.
    assert_eq!(
        integer.shortest_lift_by((0, i64::MAX), (1, i64::MAX), 2, |_, _| true, |_, _| true)?,
        Some(vec![(0, i64::MAX), (1, i64::MAX)])
    );
    let overflow = SearchError::IntegerLift(IntegerLiftError::Overflow);
    assert_eq!(
        integer.shortest_lift_by((0, i64::MAX), (3, i64::MAX), 20, |_, _| true, |_, _| true),
        Err(overflow.clone())
    );
    // Filtering a prospective endpoint must not swallow arithmetic failure.
    assert_eq!(
        integer.shortest_lift_by(
            (0, i64::MAX),
            (3, i64::MAX),
            20,
            |id, _| id != 2,
            |_, _| true
        ),
        Err(overflow.clone())
    );
    // Deliberately blocking a direction before its step avoids its arithmetic.
    assert_eq!(
        integer.shortest_lift_by(
            (0, i64::MAX),
            (3, i64::MAX),
            3,
            |_, _| true,
            |_, base| base != 2
        )?,
        Some(vec![(0, i64::MAX), (1, i64::MAX), (3, i64::MAX)])
    );
    assert_eq!(
        integer.shortest_lift_by((0, 0), (3, 0), 2, |_, _| true, |_, _| false)?,
        None
    );
    assert_eq!(
        integer.shortest_lift_by((0, 0), (1, 0), 1, |_, _| true, |_, _| true),
        Err(SearchError::Limit { limit: 1 })
    );
    // Ascending first discovery on the diamond and exact discovery budget.
    assert_eq!(
        integer.shortest_lift_by((0, 0), (3, 0), 4, |_, _| true, |_, _| true)?,
        Some(vec![(0, 0), (1, 0), (3, 0)])
    );
    assert_eq!(
        integer.shortest_lift_by((0, 0), (3, 0), 3, |_, _| true, |_, _| true),
        Err(SearchError::Limit { limit: 3 })
    );
    // Signed lower boundary on reverse direction is separately observable.
    assert_eq!(
        integer.shortest_lift_by((2, i64::MIN), (0, 0), 20, |_, _| true, |_, _| true),
        Err(overflow.clone())
    );
    assert!(overflow.source().is_some());
    assert!(!overflow.to_string().is_empty());
    Ok(())
}

fn four_rank_returns() -> Result<(), AnyError> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2])?;
    let identity = Permutation::identity(4);
    let cycle = Permutation::new(vec![1, 2, 3, 0])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, identity.clone()),
            (1, 0, identity.clone()),
            (1, 2, identity.clone()),
            (2, 1, identity),
            (2, 0, cycle.clone()),
            (0, 2, cycle.inverse()),
        ],
    )?;
    let integer = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![0; 4]),
            (1, 0, vec![0; 4]),
            (1, 2, vec![0; 4]),
            (2, 1, vec![0; 4]),
            (2, 0, vec![0, 0, 0, 1]),
            (0, 2, vec![-1, 0, 0, 0]),
        ],
    )?;
    let four = [1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0];
    assert_eq!(finite.walk(0, &four)?, Permutation::identity(4));
    assert_eq!(integer.walk(0, &four)?.offsets(), [1; 4]);
    for id in 0..4 {
        assert_eq!(integer.trace((id, -2), &four)?.last(), Some(&(id, -1)));
        let path = integer
            .shortest_lift_by(
                (id, 0),
                (id, 1),
                100,
                |_, k| (-2..=2).contains(&k),
                |_, _| true,
            )?
            .unwrap();
        assert_eq!(path.len() - 1, 12);
    }
    assert_eq!(
        integer.shortest_lift_by((0, 0), (0, 0), 1, |_, _| true, |_, _| true)?,
        Some(vec![(0, 0)])
    );
    Ok(())
}

fn admissible(id: usize, k: i64, policy: usize) -> bool {
    (-2..=2).contains(&k) && (policy != 2 || (id + k.unsigned_abs() as usize) % 3 != 1)
}

fn allowed((id, k): State, target: usize, policy: usize) -> bool {
    policy != 1 || (id % 3 + 1) % 3 == target || k == 0
}

fn independent_distances() -> Result<usize, AnyError> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2, 0, 1, 2])?;
    let finite = Connection::new(&graph, &projection, edges())?;
    let integer = IntegerConnection::new(&finite, offsets())?;
    let mut checks = 0;
    for policy in 0..3 {
        let states: Vec<_> = (0..9)
            .flat_map(|id| (-2..=2).map(move |k| (id, k)))
            .filter(|&(id, k)| admissible(id, k, policy))
            .collect();
        let n = states.len();
        let inf = usize::MAX / 4;
        let mut distance = vec![vec![inf; n]; n];
        for (i, &state) in states.iter().enumerate() {
            distance[i][i] = 0;
            for target in 0..3 {
                if target == state.0 % 3 || !allowed(state, target, policy) {
                    continue;
                }
                let next = raw_step(state, target);
                if let Some(j) = states.iter().position(|&candidate| candidate == next) {
                    distance[i][j] = 1;
                }
            }
        }
        // All-pairs dynamic programming, independent of production's petgraph BFS.
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    distance[i][j] = distance[i][j].min(distance[i][k] + distance[k][j]);
                }
            }
        }
        for (i, &start) in states.iter().enumerate() {
            for (j, &goal) in states.iter().enumerate() {
                let actual = integer.shortest_lift_by(
                    start,
                    goal,
                    n,
                    |id, k| admissible(id, k, policy),
                    |state, target| allowed(state, target, policy),
                )?;
                match actual {
                    None => assert_eq!(distance[i][j], inf),
                    Some(path) => {
                        assert_eq!(path.first(), Some(&start));
                        assert_eq!(path.last(), Some(&goal));
                        assert_eq!(path.len() - 1, distance[i][j]);
                        for pair in path.windows(2) {
                            let target = pair[1].0 % 3;
                            assert!(allowed(pair[0], target, policy));
                            assert_eq!(raw_step(pair[0], target), pair[1]);
                            assert!(admissible(pair[1].0, pair[1].1, policy));
                        }
                    }
                }
                checks += 1;
            }
        }
    }
    Ok(checks)
}

fn main() -> Result<(), AnyError> {
    let algebra = comparisons_and_coordinates()?;
    boundary_and_shape_checks()?;
    comparison_failures()?;
    four_rank_returns()?;
    search_failures_and_order()?;
    let search = independent_distances()?;
    println!(
        "Arc03 independent oracle: {algebra} algebra/coordinate assertions and {search} independently computed shortest-distance queries passed"
    );
    Ok(())
}
