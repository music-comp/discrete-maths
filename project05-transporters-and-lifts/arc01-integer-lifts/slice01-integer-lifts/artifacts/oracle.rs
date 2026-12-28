//! Independent public consumer for Project05 Arc01. See ../cdc-verification.md for rerun steps.

mod reference;

use std::error::Error;

use music_comp_discrete_maths::{
    fibre::{FibreError, Projection},
    graph::Graph,
    group::Permutation,
    transport::{Connection, IntegerConnection, IntegerLiftError as E, IntegerMap, TransportError},
};

use reference::{Case, cases, inverse, playback};

type Result<T = ()> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Default)]
struct Counts {
    maps: usize,
    pairs: usize,
    triples: usize,
    points: usize,
    connections: usize,
    traces: usize,
    boundaries: usize,
}

fn public(case: &Case) -> IntegerMap {
    IntegerMap::new(
        Permutation::new(case.images.clone()).unwrap(),
        case.offsets.clone(),
    )
    .unwrap()
}

fn check_table(actual: &IntegerMap, expected: &Case) {
    assert_eq!(actual.permutation().images(), expected.images);
    assert_eq!(actual.offsets(), expected.offsets);
}

fn maps(counts: &mut Counts) -> Result {
    for degree in 0..=3 {
        let input = cases(degree);
        let actual: Vec<_> = input.iter().map(public).collect();
        let id = IntegerMap::identity(degree);
        assert_eq!(id.permutation().images(), (0..degree).collect::<Vec<_>>());
        assert_eq!(id.offsets(), vec![0; degree]);
        for (case, map) in input.iter().zip(&actual) {
            counts.maps += 1;
            check_table(map, case);
            assert_eq!(map.compose(&id)?, *map);
            assert_eq!(id.compose(map)?, *map);
            let reverse = map.inverse()?;
            check_table(&reverse, &inverse(case).unwrap());
            assert_eq!(reverse.compose(map)?, id);
            assert_eq!(map.compose(&reverse)?, id);
            assert_eq!(
                map.apply(degree, 0),
                Err(E::Rank {
                    rank: degree,
                    degree
                })
            );
            for rank in 0..degree {
                for coordinate in [-2, 0, 3] {
                    let expected = playback(&[case], rank, coordinate).unwrap();
                    assert_eq!(map.apply(rank, coordinate)?, expected);
                    assert_eq!(reverse.apply(expected.0, expected.1)?, (rank, coordinate));
                    counts.points += 1;
                }
            }
        }
        for (a_index, a) in actual.iter().enumerate() {
            for (b_index, b) in actual.iter().enumerate() {
                counts.pairs += 1;
                let composed = b.compose(a)?;
                for rank in 0..degree {
                    let expected = playback(&[&input[a_index], &input[b_index]], rank, 0).unwrap();
                    assert_eq!(composed.permutation().images()[rank], expected.0);
                    assert_eq!(composed.offsets()[rank], expected.1);
                    for coordinate in [-2, 0, 3] {
                        let expected =
                            playback(&[&input[a_index], &input[b_index]], rank, coordinate)
                                .unwrap();
                        assert_eq!(composed.apply(rank, coordinate)?, expected);
                        let intermediate = a.apply(rank, coordinate)?;
                        assert_eq!(b.apply(intermediate.0, intermediate.1)?, expected);
                        counts.points += 1;
                    }
                }
            }
        }
        // Every degree <= 2 triple; larger degree samples preserve all first
        // maps and all permutation families in the other two positions.
        let stride = if degree < 3 { 1 } else { 27 };
        for (a_index, a) in actual.iter().enumerate() {
            for b_index in (0..actual.len()).step_by(stride) {
                for c_index in (0..actual.len()).step_by(stride) {
                    let b = &actual[b_index];
                    let c = &actual[c_index];
                    let left = c.compose(&b.compose(a)?)?;
                    let right = c.compose(b)?.compose(a)?;
                    assert_eq!(left, right);
                    for rank in 0..degree {
                        let expected = playback(
                            &[&input[a_index], &input[b_index], &input[c_index]],
                            rank,
                            0,
                        )
                        .unwrap();
                        assert_eq!(left.apply(rank, 0)?, expected);
                        counts.points += 1;
                    }
                    counts.triples += 1;
                }
            }
        }
    }
    assert_eq!(counts.maps, 184);
    assert_eq!(counts.pairs, 26_578);
    Ok(())
}

fn boundaries(counts: &mut Counts) -> Result {
    let endpoints = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    for offset in endpoints {
        let map = IntegerMap::new(Permutation::identity(1), vec![offset])?;
        match i64::try_from(-i128::from(offset)) {
            Ok(reverse) => assert_eq!(map.inverse()?.offsets(), [reverse]),
            Err(_) => assert_eq!(map.inverse(), Err(E::Overflow)),
        }
        assert_eq!(map.apply(1, i64::MAX), Err(E::Rank { rank: 1, degree: 1 }));
        for coordinate in endpoints {
            let expected = i64::try_from(i128::from(coordinate) + i128::from(offset));
            match expected {
                Ok(value) => assert_eq!(map.apply(0, coordinate)?, (0, value)),
                Err(_) => assert_eq!(map.apply(0, coordinate), Err(E::Overflow)),
            }
            counts.boundaries += 1;
        }
        for second in endpoints {
            let after = IntegerMap::new(Permutation::identity(1), vec![second])?;
            match i64::try_from(i128::from(offset) + i128::from(second)) {
                Ok(value) => assert_eq!(after.compose(&map)?.offsets(), [value]),
                Err(_) => assert_eq!(after.compose(&map), Err(E::Overflow)),
            }
            counts.boundaries += 1;
        }
    }
    assert_eq!(
        IntegerMap::new(Permutation::identity(2), vec![0]),
        Err(E::Arity {
            expected: 2,
            actual: 1
        })
    );
    assert_eq!(
        IntegerMap::identity(1).compose(&IntegerMap::identity(2)),
        Err(E::Degree {
            expected: 1,
            actual: 2
        })
    );
    // Negation must inspect the source coefficient, then place at its target.
    let nonuniform = IntegerMap::new(Permutation::new(vec![2, 0, 1])?, vec![3, -5, 8])?;
    assert_eq!(nonuniform.inverse()?.offsets(), [5, -8, -3]);
    // Typed wrapped errors preserve Error::source; local errors have none.
    assert!(E::Overflow.source().is_none());
    let wrapped = E::Transport(TransportError::Loop { vertex: 0 });
    assert!(wrapped.source().is_some());
    assert!(!wrapped.to_string().is_empty());
    Ok(())
}

fn all_walks(start: usize, maximum: usize) -> Vec<Vec<usize>> {
    let mut all = vec![Vec::new()];
    let mut frontier = vec![Vec::new()];
    for _ in 0..maximum {
        let mut next = Vec::new();
        for path in frontier {
            let current = path.last().copied().unwrap_or(start);
            for target in 0..3 {
                if target != current {
                    let mut extended = path.clone();
                    extended.push(target);
                    next.push(extended);
                }
            }
        }
        all.extend(next.iter().cloned());
        frontier = next;
    }
    all
}

fn connection_cases(counts: &mut Counts) -> Result {
    for degree in 0..=3 {
        let input = cases(degree);
        // The population varies permutations and offset tables independently.
        let trials = input.len().min(36);
        for seed in 0..trials {
            let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
            let projection = Projection::new(3, (0..degree).flat_map(|_| 0..3).collect())?;
            let mut edges = Vec::new();
            for (index, (from, to)) in [(0, 1), (1, 2), (0, 2)].into_iter().enumerate() {
                let forward = input[(seed * (index + 2) + index * 37) % input.len()].clone();
                let backward = inverse(&forward).unwrap();
                edges.push((from, to, forward));
                edges.push((to, from, backward));
            }
            let finite = Connection::new(
                &graph,
                &projection,
                edges.iter().map(|(from, to, case)| {
                    (*from, *to, Permutation::new(case.images.clone()).unwrap())
                }),
            )?;
            let lifted = IntegerConnection::new(
                &finite,
                edges
                    .iter()
                    .map(|(from, to, case)| (*from, *to, case.offsets.clone())),
            )?;
            counts.connections += 1;
            for start in 0..3 {
                for path in all_walks(start, 4) {
                    let map = lifted.walk(start, &path)?;
                    assert_eq!(map.permutation(), &finite.walk(start, &path)?);
                    let mut current = start;
                    let mut route = Vec::new();
                    for &next in &path {
                        let edge = &edges
                            .iter()
                            .find(|(x, y, _)| *x == current && *y == next)
                            .unwrap()
                            .2;
                        route.push(edge);
                        current = next;
                    }
                    for rank in 0..degree {
                        for coordinate in [-2, 0, 3] {
                            let initial = projection.fibre(start)?[rank];
                            let trace = lifted.trace((initial, coordinate), &path)?;
                            let forgotten: Vec<_> = trace.iter().map(|&(state, _)| state).collect();
                            assert_eq!(forgotten, finite.lift(initial, &path)?);
                            assert_eq!(trace.len(), path.len() + 1);
                            assert_eq!(trace[0], (initial, coordinate));
                            for (index, &(global, value)) in trace.iter().enumerate() {
                                let expected = playback(&route[..index], rank, coordinate).unwrap();
                                let base = if index == 0 { start } else { path[index - 1] };
                                assert_eq!(
                                    (global, value),
                                    (projection.fibre(base)?[expected.0], expected.1)
                                );
                                if index > 0 {
                                    assert_eq!(lifted.step(trace[index - 1], base)?, trace[index]);
                                }
                            }
                            let last = playback(&route, rank, coordinate).unwrap();
                            assert_eq!(map.apply(rank, coordinate)?, last);
                            let mut reverse_path: Vec<_> =
                                path.iter().rev().copied().skip(1).collect();
                            if !path.is_empty() {
                                reverse_path.push(start);
                            }
                            let backwards = lifted.trace(*trace.last().unwrap(), &reverse_path)?;
                            assert_eq!(backwards, trace.iter().rev().copied().collect::<Vec<_>>());
                            counts.traces += 1;
                        }
                    }
                    // Concatenation uses the actual shared base and product order.
                    for split in 0..=path.len() {
                        let middle = if split == 0 { start } else { path[split - 1] };
                        assert_eq!(
                            lifted
                                .walk(middle, &path[split..])?
                                .compose(&lifted.walk(start, &path[..split])?)?,
                            map
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

fn triangle(counts: &mut Counts, degree: usize) -> Result {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, (0..degree).flat_map(|_| 0..3).collect())?;
    let rotation: Vec<_> = (0..degree).map(|rank| (rank + 1) % degree).collect();
    let closing = Case {
        images: rotation,
        offsets: (0..degree)
            .map(|rank| i64::from(rank + 1 == degree))
            .collect(),
    };
    let reverse = inverse(&closing).unwrap();
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, Permutation::identity(degree)),
            (1, 0, Permutation::identity(degree)),
            (1, 2, Permutation::identity(degree)),
            (2, 1, Permutation::identity(degree)),
            (2, 0, Permutation::new(closing.images.clone())?),
            (0, 2, Permutation::new(reverse.images.clone())?),
        ],
    )?;
    let lifted = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![0; degree]),
            (1, 0, vec![0; degree]),
            (1, 2, vec![0; degree]),
            (2, 1, vec![0; degree]),
            (2, 0, closing.offsets.clone()),
            (0, 2, reverse.offsets.clone()),
        ],
    )?;
    let positive: Vec<_> = (0..degree).flat_map(|_| [1, 2, 0]).collect();
    let negative: Vec<_> = (0..degree).flat_map(|_| [2, 1, 0]).collect();
    assert_eq!(
        lifted.walk(0, &positive)?.permutation(),
        &Permutation::identity(degree)
    );
    assert_eq!(lifted.walk(0, &positive)?.offsets(), vec![1; degree]);
    assert_eq!(lifted.walk(0, &negative)?.offsets(), vec![-1; degree]);
    for &state in projection.fibre(0)? {
        for coordinate in [-3, 0, 8] {
            let forward = lifted.trace((state, coordinate), &positive)?;
            assert_eq!(*forward.last().unwrap(), (state, coordinate + 1));
            let back = lifted.trace(*forward.last().unwrap(), &negative)?;
            assert_eq!(*back.last().unwrap(), (state, coordinate));
            counts.traces += 2;
        }
    }
    counts.connections += 1;
    Ok(())
}

fn disconnected(counts: &mut Counts) -> Result {
    let graph = Graph::new(9, &[(0, 1), (2, 3), (4, 5)])?;
    // Degree 0 edge, degree 3 edge, degree 1 edge, occupied and empty isolates.
    let projection = Projection::new(9, vec![2, 4, 3, 5, 2, 6, 6, 3, 2, 3, 7])?;
    let cycle = Permutation::new(vec![2, 0, 1])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, Permutation::identity(0)),
            (1, 0, Permutation::identity(0)),
            (2, 3, cycle.clone()),
            (3, 2, cycle.inverse()),
            (4, 5, Permutation::identity(1)),
            (5, 4, Permutation::identity(1)),
        ],
    )?;
    let offsets = vec![
        (0, 1, vec![]),
        (1, 0, vec![]),
        (2, 3, vec![4, -2, 7]),
        (3, 2, vec![2, -7, -4]),
        (4, 5, vec![-3]),
        (5, 4, vec![3]),
    ];
    let lifted = IntegerConnection::new(&finite, offsets.clone())?;
    assert_eq!(lifted.walk(0, &[1, 0])?, IntegerMap::identity(0));
    assert_eq!(lifted.walk(6, &[])?, IntegerMap::identity(2));
    assert_eq!(lifted.walk(8, &[])?, IntegerMap::identity(0));
    assert_eq!(lifted.trace((5, i64::MIN), &[])?, [(5, i64::MIN)]);
    assert_eq!(lifted.step((0, 10), 3)?, (9, 14));
    assert_eq!(lifted.step((4, 10), 3)?, (2, 8));
    assert!(matches!(
        lifted.step((11, 0), usize::MAX),
        Err(E::Transport(TransportError::Fibre(
            FibreError::InvalidState { .. }
        )))
    ));
    assert!(matches!(
        lifted.walk(9, &[]),
        Err(E::Transport(TransportError::InvalidVertex { .. }))
    ));
    assert!(matches!(
        lifted.edge(6, 6),
        Err(E::Transport(TransportError::Loop { .. }))
    ));
    assert!(matches!(
        lifted.edge(6, 5),
        Err(E::Transport(TransportError::Nonedge { .. }))
    ));
    let mut bad = offsets.clone();
    bad.push((9, 0, vec![]));
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Transport(TransportError::InvalidVertex { .. }))
    ));
    let mut bad = offsets.clone();
    bad.push((0, 0, vec![]));
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Transport(TransportError::Loop { .. }))
    ));
    let mut bad = offsets.clone();
    bad.push((0, 2, vec![]));
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Transport(TransportError::Nonedge { .. }))
    ));
    let mut bad = offsets.clone();
    bad.push((0, 1, vec![42]));
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Duplicate { from: 0, to: 1 })
    ));
    let mut bad = offsets.clone();
    bad[2].2 = vec![0, 1];
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Arity {
            expected: 3,
            actual: 2
        })
    ));
    let mut bad = offsets.clone();
    bad.remove(0);
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Missing { from: 0, to: 1 })
    ));
    let mut bad = offsets.clone();
    bad[3].2 = vec![-4, 2, -7];
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::InconsistentInverse { from: 2, to: 3 })
    ));
    let mut bad = offsets.clone();
    bad[2].2[0] = i64::MIN;
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Overflow)
    ));
    // The reverse input can have MIN even when the forward inverse would
    // merely disagree; representability is checked both ways before equality.
    let mut bad = offsets.clone();
    bad[3].2[1] = i64::MIN;
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Overflow)
    ));
    // Coverage precedes any inverse arithmetic, independently of input order.
    let mut bad = offsets.clone();
    bad[2].2[0] = i64::MIN;
    bad.remove(0);
    bad.reverse();
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Missing { from: 0, to: 1 })
    ));
    // An earlier malformed entry wins over an invalid endpoint later in input.
    let mut bad = offsets;
    bad[0].2.push(1);
    bad.push((usize::MAX, 0, vec![]));
    assert!(matches!(
        IntegerConnection::new(&finite, bad),
        Err(E::Arity {
            expected: 0,
            actual: 1
        })
    ));
    let empty_graph = Graph::new(0, &[])?;
    let empty_projection = Projection::new(0, vec![])?;
    let finite = Connection::new(&empty_graph, &empty_projection, [])?;
    let empty = IntegerConnection::new(&finite, [])?;
    assert!(empty.walk(0, &[]).is_err());
    assert!(empty.trace((0, 0), &[]).is_err());
    counts.connections += 2;
    Ok(())
}

fn overflow_paths(counts: &mut Counts) -> Result {
    let graph = Graph::new(3, &[(0, 1), (1, 2)])?;
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, Permutation::identity(2)),
            (1, 0, Permutation::identity(2)),
            (1, 2, Permutation::identity(2)),
            (2, 1, Permutation::identity(2)),
        ],
    )?;
    let lifted = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![1, i64::MAX]),
            (1, 0, vec![-1, -i64::MAX]),
            (1, 2, vec![0, 1]),
            (2, 1, vec![0, -1]),
        ],
    )?;
    assert_eq!(lifted.walk(0, &[1, 0])?, IntegerMap::identity(2));
    assert_eq!(lifted.trace((0, i64::MAX), &[1, 0]), Err(E::Overflow));
    assert_eq!(lifted.trace((1, i64::MIN), &[0, 1]), Err(E::Overflow));
    assert_eq!(lifted.walk(0, &[1, 2]), Err(E::Overflow));
    assert_eq!(lifted.trace((0, 0), &[1, 2])?, [(0, 0), (1, 1), (2, 1)]);
    assert_eq!(
        lifted.trace((3, -i64::MAX), &[1, 2])?,
        [(3, -i64::MAX), (4, 0), (5, 1)]
    );
    assert_eq!(lifted.walk(0, &[1, 2, 1, 0]), Err(E::Overflow));
    // First path failure is arithmetic even if a later destination is invalid.
    assert_eq!(lifted.trace((0, i64::MAX), &[1, 99]), Err(E::Overflow));
    assert!(matches!(
        lifted.trace((0, 0), &[99, 1]),
        Err(E::Transport(TransportError::InvalidVertex {
            vertex: 99,
            ..
        }))
    ));
    counts.connections += 1;
    Ok(())
}

fn main() -> Result {
    let mut counts = Counts::default();
    maps(&mut counts)?;
    boundaries(&mut counts)?;
    connection_cases(&mut counts)?;
    triangle(&mut counts, 2)?;
    triangle(&mut counts, 4)?;
    disconnected(&mut counts)?;
    overflow_paths(&mut counts)?;
    println!(
        "PASS maps={} pairs={} triples={} points={} connections={} traces={} boundary_cases={}",
        counts.maps,
        counts.pairs,
        counts.triples,
        counts.points,
        counts.connections,
        counts.traces,
        counts.boundaries
    );
    Ok(())
}
