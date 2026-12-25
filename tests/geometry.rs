use music_comp_discrete_maths::cyclic::CycleError;
use music_comp_discrete_maths::geometry::{
    GeometryError as E, LiftError, align, lift, lift_steps, project, representative,
};
use music_comp_discrete_maths::traversal::{DirectedPaths, Direction};

fn graph_check<const N: usize>() {
    let edges: Vec<_> = (0..N)
        .flat_map(|a| (0..N).filter(move |&b| a != b).map(move |b| (a, b)))
        .collect();
    for mask in 0..(1usize << edges.len()) {
        let mut adjacency = [[false; N]; N];
        for (bit, &(a, b)) in edges.iter().enumerate() {
            adjacency[a][b] = mask & (1 << bit) != 0;
        }
        let graph = DirectedPaths::<N>::new(|a, b| adjacency[a][b]);
        let mut expected = Vec::new();
        // Base-N words in numerical order give an independent lexical oracle.
        for mut word in 0..N.pow(N as u32) {
            let mut path = [0; N];
            for i in (0..N).rev() {
                path[i] = word % N;
                word /= N;
            }
            let unique = (0..N).all(|i| (0..i).all(|j| path[i] != path[j]));
            let connected = path.windows(2).all(|p| adjacency[p[0]][p[1]]);
            if unique && connected {
                expected.push(path);
            }
        }
        assert_eq!(
            graph.paths().collect::<Vec<_>>(),
            expected,
            "N={N}, mask={mask}"
        );
        assert_eq!(graph.first(), expected.first().copied());
    }
}

#[test]
fn all_small_directed_graphs() {
    graph_check::<0>();
    graph_check::<1>();
    graph_check::<2>();
    graph_check::<3>();
    graph_check::<4>();
}

#[test]
fn projections_and_translations() {
    assert_eq!(project(12, [-1, 13, 13, i64::MIN]), Ok([11, 1, 1, 4]));
    assert_eq!(project(0, []), Err(E::Cycle(CycleError::ZeroPeriod)));
    assert_eq!(representative(12, [25, -2, 37], 0), Ok([1, -26, 13]));
    assert_eq!(representative(12, [25, -2, 37], 1), Ok([37, 10, 49]));
    assert_eq!(representative(12, [], 0), Err(E::Empty));
    assert_eq!(
        representative(12, [0], 1),
        Err(E::Index { index: 1, len: 1 })
    );
    assert_eq!(
        align(
            [i64::MIN, i64::MIN + 1],
            0,
            i64::MAX - 1,
            i64::MIN..=i64::MAX
        ),
        Ok([i64::MAX - 1, i64::MAX])
    );
    assert_eq!(
        align([0, 12, -3], 0, 4, 0..=12),
        Err(E::OutOfBounds {
            index: 1,
            coordinate: 16
        })
    );
    assert_eq!(
        align([0], 0, 0, std::ops::RangeInclusive::new(1, 0)),
        Err(E::InvalidBounds)
    );
    assert_eq!(
        representative(12, [i64::MAX, i64::MIN], 0),
        Err(E::OutOfBounds {
            index: 1,
            coordinate: i128::from(i64::MIN) + 7 - i128::from(i64::MAX)
        })
    );
}

#[test]
fn lifts_preserve_order_and_report_first_failure() {
    let input = [7, 0, 9, 2];
    let up = lift(12, input, Direction::Forward, -100..=100).unwrap();
    assert_eq!(up, [9, 2, 12, 7]);
    assert_eq!(lift(12, up, Direction::Backward, -100..=100), Ok(input));
    let trace = lift_steps(12, input, Direction::Forward, -100..=100, 4).unwrap();
    assert_eq!(trace[4], input.map(|v| v + 12));
    let down = lift_steps(12, input, Direction::Backward, -100..=100, 4).unwrap();
    assert_eq!(down[4], input.map(|v| v - 12));
    assert_eq!(
        lift_steps(12, [0, 7], Direction::Forward, 0..=18, 2),
        Err(LiftError {
            step: 2,
            error: E::OutOfBounds {
                index: 1,
                coordinate: 19
            }
        })
    );
    assert_eq!(
        lift_steps(12, [0, 12], Direction::Forward, 1..=2, 0),
        Err(LiftError {
            step: 0,
            error: E::Cycle(CycleError::NotIncreasing { index: 1 })
        })
    );
    assert_eq!(
        lift_steps(12, [0, 7], Direction::Forward, 0..=7, 0),
        Ok(vec![[0, 7]])
    );
    assert_eq!(
        lift(1, [i64::MAX], Direction::Forward, i64::MIN..=i64::MAX),
        Err(E::OutOfBounds {
            index: 0,
            coordinate: i128::from(i64::MAX) + 1
        })
    );
    assert_eq!(
        lift(u32::MAX, [0], Direction::Backward, i64::MIN..=i64::MAX),
        Ok([-i64::from(u32::MAX)])
    );
}
