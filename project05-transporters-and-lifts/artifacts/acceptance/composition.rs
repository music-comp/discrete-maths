//! External composition of finite transport, integer lifts and bounded search.
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::{FiniteAction, GroupError, Permutation, PermutationGroup},
    transport::{
        Connection, IntegerConnection, IntegerLiftError, IntegerMap, SearchError, TransportError,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    // Global IDs interleave the two ranks of each vertex.
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2])?;
    let id = Permutation::identity(2);
    let swap = Permutation::new(vec![1, 0])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, id.clone()),
            (1, 0, id.clone()),
            (1, 2, id.clone()),
            (2, 1, id),
            (2, 0, swap.clone()),
            (0, 2, swap.clone()),
        ],
    )?;
    let lift = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![0, 0]),
            (1, 0, vec![0, 0]),
            (1, 2, vec![0, 0]),
            (2, 1, vec![0, 0]),
            (2, 0, vec![0, 1]),
            (0, 2, vec![-1, 0]),
        ],
    )?;
    let lap = [1, 2, 0];
    let twice = [1, 2, 0, 1, 2, 0];
    let reverse = [2, 1, 0];
    let once = lift.walk(0, &lap)?;
    let twice_map = lift.walk(0, &twice)?;
    assert_eq!(once.permutation(), &swap);
    assert_eq!(once.offsets(), [0, 1]);
    assert_eq!(twice_map.permutation(), &Permutation::identity(2));
    assert_eq!(twice_map.offsets(), [1, 1]);
    assert_eq!(once.compose(&once)?, twice_map);
    assert_eq!(lift.walk(0, &reverse)?, once.inverse()?);
    assert_eq!(lift.walk(0, &[])?, IntegerMap::identity(2));
    assert_eq!(
        lift.trace((0, 7), &twice)?,
        [(0, 7), (1, 7), (2, 7), (3, 7), (4, 7), (5, 7), (0, 8)]
    );
    assert_eq!(finite.lift(0, &twice)?, [0, 1, 2, 3, 4, 5, 0]);

    // The same finite identity is witnessed by zero and two laps.
    let four = lap.repeat(4);
    let four_map = lift.walk(0, &four)?;
    assert_eq!(four_map.permutation(), &Permutation::identity(2));
    assert_eq!(four_map.offsets(), [2, 2]);
    let group = PermutationGroup::new(2, &[once.permutation().clone()], 2)?;
    let action = FiniteAction::new(&group, 3, |g| {
        let mut images = g.images().to_vec();
        images.push(2);
        Permutation::new(images).expect("extended permutation")
    })?;
    let finite_goal = twice_map.permutation().apply(0).expect("valid rank");
    let witnesses: Vec<_> = action.transporters(0, finite_goal)?.cloned().collect();
    assert_eq!(witnesses, [Permutation::identity(2)]);
    assert_eq!(action.transporters(0, 1)?.count(), 1);
    assert_eq!(action.transporters(0, 2)?.count(), 0);
    assert!(matches!(
        action.transporters(0, 3),
        Err(GroupError::PointOutOfRange {
            point: 3,
            points: 3
        })
    ));
    assert_eq!(lift.walk(0, &four)?.permutation(), twice_map.permutation());
    assert_eq!(lift.compare(0, &twice, &[])?, twice_map);
    assert_eq!(lift.compare(0, &[], &twice)?, twice_map.inverse()?);
    assert_eq!(
        lift.compare(0, &lap, &[1]),
        Err(IntegerLiftError::Transport(TransportError::JoinMismatch {
            expected: 0,
            actual: 1
        }))
    );

    // Rebase representatives, then relabel ranks at selected vertices.
    let shifts = vec![vec![2, -3], vec![7, 1], vec![-4, 6]];
    let rebased = lift.rebase(&shifts)?;
    let frames = [swap.clone(), Permutation::identity(2), swap];
    let (new_finite, data) = rebased.reframe(&frames)?;
    let reframed = IntegerConnection::new(&new_finite, data)?;
    let old = lift.step((0, 7), 1)?;
    let rebased_step = rebased.step((0, 7 - shifts[0][0]), 1)?;
    assert_eq!((rebased_step.0, rebased_step.1 + shifts[1][0]), old);
    let framed_step = reframed.step((3, 7 - shifts[0][0]), 1)?;
    assert_eq!((framed_step.0, framed_step.1 + shifts[1][0]), old);

    // Limit movement to the forward triangle. The complete goal requires two laps.
    let allow = |(id, _): (usize, i64), to| matches!((id % 3, to), (0, 1) | (1, 2) | (2, 0));
    let goal = *lift
        .trace((0, 7), &twice)?
        .last()
        .expect("trace includes start");
    assert_eq!(goal, (0, 8));
    let witnessed_rank = action
        .induced(&witnesses[0])
        .expect("witness belongs to group")
        .apply(0)
        .expect("valid rank");
    assert_eq!(witnessed_rank, finite_goal);
    assert_eq!(projection.fibre(0)?[witnessed_rank], goal.0);
    let path = lift
        .shortest_lift_by((0, 7), goal, 8, |_, k| (7..=8).contains(&k), allow)?
        .expect("two laps reach the goal");
    assert_eq!(
        path,
        [(0, 7), (1, 7), (2, 7), (3, 7), (4, 7), (5, 7), (0, 8)]
    );
    for pair in path.windows(2) {
        assert_eq!(lift.step(pair[0], projection.project(pair[1].0)?)?, pair[1]);
    }
    assert_eq!(
        lift.shortest_lift_by((0, 7), (0, 7), 1, |_, _| true, allow)?,
        Some(vec![(0, 7)])
    );
    assert_eq!(
        lift.shortest_lift_by((0, 7), (0, 8), 8, |_, _| true, |_, _| false)?,
        None
    );
    assert_eq!(
        lift.shortest_lift_by((0, 7), goal, 1, |_, _| true, allow),
        Err(SearchError::Limit { limit: 1 })
    );
    assert_eq!(
        lift.shortest_lift_by((0, 7), goal, 8, |id, _| id != 3, allow)?,
        None
    );
    assert_eq!(
        lift.shortest_lift_by((0, 7), goal, 8, |_, k| k == 7, allow),
        Err(SearchError::InvalidPayload { state: 0 })
    );
    assert_eq!(lift.step((5, i64::MAX), 0), Err(IntegerLiftError::Overflow));
    assert_eq!(
        lift.shortest_lift_by((5, i64::MAX), (0, 0), 8, |_, _| true, allow),
        Err(SearchError::IntegerLift(IntegerLiftError::Overflow))
    );
    assert_eq!(
        lift.shortest_lift_by((5, i64::MAX), (0, 0), 8, |_, _| true, |_, _| false)?,
        None
    );
    assert_eq!(
        IntegerMap::new(Permutation::identity(1), vec![i64::MIN])?.inverse(),
        Err(IntegerLiftError::Overflow)
    );
    assert!(lift.trace((99, 0), &[]).is_err());
    compare_noncommuting()?;
    println!("Two laps restore the rank and raise the coordinate by one.");
    Ok(())
}

fn compare_noncommuting() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2, 0, 1, 2])?;
    let id = Permutation::identity(3);
    let a = Permutation::new(vec![1, 0, 2])?;
    let b = Permutation::new(vec![0, 2, 1])?;
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, a.clone()),
            (1, 0, a),
            (1, 2, id.clone()),
            (2, 1, id),
            (0, 2, b.clone()),
            (2, 0, b),
        ],
    )?;
    let lift = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![0; 3]),
            (1, 0, vec![0; 3]),
            (1, 2, vec![0; 3]),
            (2, 1, vec![0; 3]),
            (0, 2, vec![0; 3]),
            (2, 0, vec![0; 3]),
        ],
    )?;
    let a = lift.trace((3, 9), &[1, 2])?;
    let b = lift.trace((3, 9), &[2])?;
    assert_eq!(a.last(), Some(&(2, 9)));
    assert_eq!(b.last(), Some(&(8, 9)));
    let comparison = lift.compare(0, &[1, 2], &[2])?;
    assert_eq!(comparison.permutation().images(), [1, 2, 0]);
    let rank = projection
        .fibre(2)?
        .binary_search(&b[1].0)
        .expect("arrival in fibre");
    let (rank, k) = comparison.apply(rank, b[1].1)?;
    assert_eq!((projection.fibre(2)?[rank], k), a[2]);
    assert_eq!(lift.compare(0, &[2], &[1, 2])?, comparison.inverse()?);
    Ok(())
}
