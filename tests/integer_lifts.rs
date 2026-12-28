//! Public checks for integer transport over finite connections.

use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{Connection, IntegerConnection, IntegerLiftError as E, IntegerMap, TransportError},
};

fn triangle() -> (Graph, Projection) {
    (
        Graph::new(3, &[(0, 1), (1, 2), (0, 2)]).unwrap(),
        Projection::new(3, vec![0, 1, 2, 0, 1, 2]).unwrap(),
    )
}

fn finite<'a>(g: &'a Graph, p: &'a Projection) -> Connection<'a> {
    let id = Permutation::identity(2);
    let swap = Permutation::new(vec![1, 0]).unwrap();
    Connection::new(
        g,
        p,
        [
            (0, 1, id.clone()),
            (1, 0, id.clone()),
            (1, 2, id.clone()),
            (2, 1, id),
            (2, 0, swap.clone()),
            (0, 2, swap),
        ],
    )
    .unwrap()
}

fn offsets() -> Vec<(usize, usize, Vec<i64>)> {
    vec![
        (0, 1, vec![0, 0]),
        (1, 0, vec![0, 0]),
        (1, 2, vec![0, 0]),
        (2, 1, vec![0, 0]),
        (2, 0, vec![0, 1]),
        (0, 2, vec![-1, 0]),
    ]
}

fn map(images: Vec<usize>, offsets: Vec<i64>) -> IntegerMap {
    IntegerMap::new(Permutation::new(images).unwrap(), offsets).unwrap()
}

#[test]
fn map_laws_and_order() {
    let a = map(vec![1, 0, 2], vec![4, -2, 3]);
    let b = map(vec![0, 2, 1], vec![-1, 5, 2]);
    let c = map(vec![2, 0, 1], vec![7, 1, -4]);
    let ab = a.compose(&b).unwrap();
    let ba = b.compose(&a).unwrap();
    assert_ne!(ab, ba);
    assert_eq!(ab.permutation().images(), [1, 2, 0]);
    assert_eq!(ab.offsets(), [3, 8, 0]);
    for rank in 0..3 {
        for coordinate in [-10, 0, 10] {
            let (r, k) = b.apply(rank, coordinate).unwrap();
            assert_eq!(ab.apply(rank, coordinate), a.apply(r, k));
            let (r, k) = a.apply(rank, coordinate).unwrap();
            assert_eq!(ba.apply(rank, coordinate), b.apply(r, k));
            assert_eq!(a.inverse().unwrap().apply(r, k), Ok((rank, coordinate)));
        }
    }
    assert_eq!(a.inverse().unwrap().offsets(), [2, -4, -3]);
    assert_eq!(
        a.inverse().unwrap().compose(&a),
        Ok(IntegerMap::identity(3))
    );
    assert_eq!(
        a.compose(&a.inverse().unwrap()),
        Ok(IntegerMap::identity(3))
    );
    assert_eq!(a.compose(&IntegerMap::identity(3)), Ok(a.clone()));
    assert_eq!(IntegerMap::identity(3).compose(&a), Ok(a.clone()));
    assert_eq!(
        a.compose(&b).unwrap().compose(&c),
        a.compose(&b.compose(&c).unwrap())
    );
    assert!(matches!(
        a.compose(&IntegerMap::identity(2)),
        Err(E::Degree { .. })
    ));
    assert!(matches!(a.apply(3, 0), Err(E::Rank { rank: 3, degree: 3 })));
    assert!(matches!(
        IntegerMap::new(Permutation::identity(2), vec![0]),
        Err(E::Arity {
            expected: 2,
            actual: 1
        })
    ));
    assert_eq!(
        IntegerMap::identity(0).inverse(),
        Ok(IntegerMap::identity(0))
    );
}

#[test]
fn validation_order_and_inverse_indexing() {
    let (g, p) = triangle();
    let c = finite(&g, &p);
    let mut data = offsets();
    data.push((9, 0, vec![]));
    assert!(matches!(
        IntegerConnection::new(&c, data),
        Err(E::Transport(TransportError::InvalidVertex { .. }))
    ));
    let mut data = offsets();
    data.push((0, 0, vec![]));
    assert!(matches!(
        IntegerConnection::new(&c, data),
        Err(E::Transport(TransportError::Loop { .. }))
    ));
    let sparse = Graph::new(3, &[(0, 1)]).unwrap();
    let sparse_p = Projection::new(3, vec![0, 1]).unwrap();
    let sparse_c = Connection::new(
        &sparse,
        &sparse_p,
        [
            (0, 1, Permutation::identity(1)),
            (1, 0, Permutation::identity(1)),
        ],
    )
    .unwrap();
    assert!(matches!(
        IntegerConnection::new(&sparse_c, [(0, 2, vec![])]),
        Err(E::Transport(TransportError::Nonedge { .. }))
    ));
    let mut data = offsets();
    data.push((0, 1, vec![]));
    assert!(matches!(
        IntegerConnection::new(&c, data),
        Err(E::Duplicate { from: 0, to: 1 })
    ));
    let mut data = offsets();
    data[0].2.clear();
    assert!(matches!(
        IntegerConnection::new(&c, data),
        Err(E::Arity {
            expected: 2,
            actual: 0
        })
    ));
    let mut data = offsets();
    data.pop();
    assert!(matches!(
        IntegerConnection::new(&c, data),
        Err(E::Missing { from: 0, to: 2 })
    ));
    let mut data = offsets();
    data[5].2 = vec![0, -1];
    assert!(matches!(
        IntegerConnection::new(&c, data),
        Err(E::InconsistentInverse { from: 0, to: 2 })
    ));
    let lifted = IntegerConnection::new(&c, offsets()).unwrap();
    assert!(std::ptr::eq(lifted.connection(), &c));
    assert_eq!(lifted.edge(0, 2).unwrap().offsets(), [-1, 0]);
    assert!(lifted.edge(0, 0).is_err());
}

#[test]
fn triangle_traces_and_finite_projection() {
    let (g, p) = triangle();
    let c = finite(&g, &p);
    let lift = IntegerConnection::new(&c, offsets()).unwrap();
    let lap = [1, 2, 0];
    let reverse = [2, 1, 0];
    assert_eq!(lift.walk(0, &[]), Ok(IntegerMap::identity(2)));
    assert_eq!(lift.walk(0, &lap).unwrap().offsets(), [0, 1]);
    assert_eq!(lift.walk(0, &reverse).unwrap().offsets(), [-1, 0]);
    assert_eq!(lift.walk(0, &[1, 2, 0, 1, 2, 0]).unwrap().offsets(), [1, 1]);
    assert_eq!(
        lift.walk(0, &[2, 1, 0, 2, 1, 0]).unwrap().offsets(),
        [-1, -1]
    );
    let first = lift.walk(0, &[1, 2]).unwrap();
    let last = lift.walk(2, &[0]).unwrap();
    assert_eq!(last.compose(&first), lift.walk(0, &lap));
    for (rank, state) in [0, 3].into_iter().enumerate() {
        for path in [&lap[..], &reverse[..], &[1, 2, 0, 1, 2, 0], &[]] {
            let trace = lift.trace((state, 17), path).unwrap();
            let finite_trace = c.lift(state, path).unwrap();
            assert_eq!(trace.iter().map(|p| p.0).collect::<Vec<_>>(), finite_trace);
            let map = lift.walk(0, path).unwrap();
            let (r, k) = map.apply(rank, 17).unwrap();
            assert_eq!(trace.last().copied(), Some((p.fibre(0).unwrap()[r], k)));
        }
        let forward = lift.trace((state, 17), &[1, 2, 0, 1, 2, 0]).unwrap();
        assert_eq!(forward.last(), Some(&(state, 18)));
        let backward = lift.trace((state, 18), &[2, 1, 0, 2, 1, 0]).unwrap();
        assert_eq!(backward.last(), Some(&(state, 17)));
        assert_eq!(
            lift.step((state, 17), 1),
            Ok((p.fibre(1).unwrap()[rank], 17))
        );
    }
    assert!(lift.trace((6, 0), &[]).is_err());
    assert!(lift.walk(3, &[]).is_err());
    assert!(lift.trace((0, 0), &[1, 1]).is_err());
}

#[test]
fn topology_and_empty_fibres() {
    let g = Graph::new(7, &[(0, 1), (2, 3), (4, 5)]).unwrap();
    let p = Projection::new(7, vec![2, 4, 3, 5, 2, 6, 6, 3, 2, 3]).unwrap();
    let z = Permutation::identity(0);
    let three = Permutation::new(vec![2, 0, 1]).unwrap();
    let one = Permutation::identity(1);
    let c = Connection::new(
        &g,
        &p,
        [
            (0, 1, z.clone()),
            (1, 0, z),
            (2, 3, three.clone()),
            (3, 2, three.inverse()),
            (4, 5, one.clone()),
            (5, 4, one),
        ],
    )
    .unwrap();
    let lift = IntegerConnection::new(
        &c,
        [
            (0, 1, vec![]),
            (1, 0, vec![]),
            (2, 3, vec![1, 2, 3]),
            (3, 2, vec![-2, -3, -1]),
            (4, 5, vec![4]),
            (5, 4, vec![-4]),
        ],
    )
    .unwrap();
    assert_eq!(lift.walk(0, &[1, 0]), Ok(IntegerMap::identity(0)));
    assert_eq!(lift.walk(6, &[]), Ok(IntegerMap::identity(2)));
    assert_eq!(lift.step((0, 0), 3), Ok((9, 1)));
    assert_eq!(lift.step((4, 0), 3), Ok((2, 2)));
    assert_eq!(lift.trace((9, 1), &[2]), Ok(vec![(9, 1), (0, 0)]));
}

#[test]
fn overflow_domains() {
    let min = map(vec![0], vec![i64::MIN]);
    assert_eq!(min.inverse(), Err(E::Overflow));
    assert_eq!(min.apply(0, 0), Ok((0, i64::MIN)));
    assert_eq!(min.apply(0, -1), Err(E::Overflow));
    let plus = map(vec![0], vec![1]);
    let minus = map(vec![0], vec![-1]);
    assert_eq!(plus.apply(0, i64::MAX), Err(E::Overflow));
    assert_eq!(minus.apply(0, i64::MIN), Err(E::Overflow));
    assert_eq!(
        map(vec![0], vec![i64::MAX]).compose(&plus),
        Err(E::Overflow)
    );
    assert_eq!(min.compose(&minus), Err(E::Overflow));

    let g = Graph::new(3, &[(0, 1), (1, 2)]).unwrap();
    let p = Projection::new(3, vec![0, 1, 2]).unwrap();
    let c = Connection::new(
        &g,
        &p,
        g.arcs().map(|(a, b)| (a, b, Permutation::identity(1))),
    )
    .unwrap();
    assert!(matches!(
        IntegerConnection::new(
            &c,
            [
                (0, 1, vec![i64::MIN]),
                (1, 0, vec![0]),
                (1, 2, vec![1]),
                (2, 1, vec![-1])
            ]
        ),
        Err(E::Overflow)
    ));
    let lift = IntegerConnection::new(
        &c,
        [
            (0, 1, vec![i64::MAX]),
            (1, 0, vec![-i64::MAX]),
            (1, 2, vec![1]),
            (2, 1, vec![-1]),
        ],
    )
    .unwrap();
    assert_eq!(lift.walk(0, &[1, 0]), Ok(IntegerMap::identity(1)));
    assert_eq!(lift.trace((1, i64::MAX), &[2, 1]), Err(E::Overflow));
    assert_eq!(lift.trace((0, i64::MAX), &[1, 0]), Err(E::Overflow));
    assert_eq!(lift.walk(0, &[1, 2]), Err(E::Overflow));
    assert_eq!(
        lift.trace((0, i64::MIN), &[1, 2]),
        Ok(vec![(0, i64::MIN), (1, -1), (2, 0)])
    );
    assert_eq!(lift.walk(0, &[1, 2, 1]), Err(E::Overflow));
    assert_eq!(
        lift.trace((0, i64::MIN), &[1, 2, 1]).unwrap().last(),
        Some(&(1, -1))
    );
}

#[test]
fn trace_ignores_other_rank_overflow() {
    let (g, p) = triangle();
    let c = finite(&g, &p);
    let mut data = offsets();
    data[0].2 = vec![0, i64::MAX];
    data[1].2 = vec![0, -i64::MAX];
    data[2].2 = vec![0, 1];
    data[3].2 = vec![0, -1];
    let lift = IntegerConnection::new(&c, data).unwrap();
    assert_eq!(lift.walk(0, &[1, 2]), Err(E::Overflow));
    assert_eq!(
        lift.trace((0, 0), &[1, 2]),
        Ok(vec![(0, 0), (1, 0), (2, 0)])
    );
    assert_eq!(lift.trace((3, 0), &[1, 2]), Err(E::Overflow));
}

#[test]
fn comparison_uses_actual_second_arrival() {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)]).unwrap();
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2, 0, 1, 2]).unwrap();
    let a = Permutation::new(vec![1, 0, 2]).unwrap();
    let b = Permutation::new(vec![0, 2, 1]).unwrap();
    let id = Permutation::identity(3);
    let finite = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, a.clone()),
            (1, 0, a),
            (1, 2, id.clone()),
            (2, 1, id.clone()),
            (0, 2, b.clone()),
            (2, 0, b),
        ],
    )
    .unwrap();
    let lift = IntegerConnection::new(
        &finite,
        [
            (0, 1, vec![4, -2, 3]),
            (1, 0, vec![2, -4, -3]),
            (1, 2, vec![0, 0, 0]),
            (2, 1, vec![0, 0, 0]),
            (0, 2, vec![-1, 5, 2]),
            (2, 0, vec![1, -2, -5]),
        ],
    )
    .unwrap();
    let a = lift.walk(0, &[1, 2]).unwrap();
    let b = lift.walk(0, &[2]).unwrap();
    let comparison = lift.compare(0, &[1, 2], &[2]).unwrap();
    let wrong = b.inverse().unwrap().compose(&a).unwrap();
    assert_ne!(comparison, wrong);
    for rank in 0..3 {
        let (r, k) = b.apply(rank, 11).unwrap();
        assert_eq!(comparison.apply(r, k), a.apply(rank, 11));
    }
    assert_eq!(lift.compare(0, &[2], &[1, 2]), comparison.inverse());
    assert_eq!(lift.compare(0, &[], &[]), Ok(IntegerMap::identity(3)));
    assert_eq!(
        lift.compare(0, &[1], &[2]),
        Err(E::Transport(TransportError::JoinMismatch {
            expected: 1,
            actual: 2
        }))
    );
    assert!(matches!(
        lift.compare(0, &[0], &[9]),
        Err(E::Transport(TransportError::Loop { .. }))
    ));
    assert!(matches!(
        lift.compare(0, &[1], &[9]),
        Err(E::Transport(TransportError::InvalidVertex { .. }))
    ));
}

#[test]
fn rebase_and_reframe_reconstruct_every_step() {
    let (g, p) = triangle();
    let c = finite(&g, &p);
    let lift = IntegerConnection::new(&c, offsets()).unwrap();
    let shifts = vec![vec![2, -3], vec![7, 1], vec![-4, 6]];
    let rebased = lift.rebase(&shifts).unwrap();
    let frames = [
        Permutation::new(vec![1, 0]).unwrap(),
        Permutation::identity(2),
        Permutation::new(vec![1, 0]).unwrap(),
    ];
    let (finite_new, data) = rebased.reframe(&frames).unwrap();
    let reframed = IntegerConnection::new(&finite_new, data).unwrap();
    for (x, y) in g.arcs() {
        for (i, &id) in p.fibre(x).unwrap().iter().enumerate() {
            let (next, k) = lift.step((id, 10), y).unwrap();
            let j = p.fibre(y).unwrap().binary_search(&next).unwrap();
            let (new_id, new_k) = rebased.step((id, 10 - shifts[x][i]), y).unwrap();
            assert_eq!(new_id, next);
            assert_eq!(new_k + shifts[y][j], k);
            let ni = frames[x].apply(i).unwrap();
            let nj = frames[y].apply(j).unwrap();
            let (out, out_k) = reframed
                .step((p.fibre(x).unwrap()[ni], 10 - shifts[x][i]), y)
                .unwrap();
            assert_eq!(out, p.fibre(y).unwrap()[nj]);
            assert_eq!(out_k + shifts[y][j], k);
        }
    }
    let old = lift.walk(0, &[1, 2, 0]).unwrap();
    let new = rebased.walk(0, &[1, 2, 0]).unwrap();
    // A single lap changes rank, so the representative shifts do not cancel.
    assert_ne!(old.offsets(), new.offsets());
    for i in 0..2 {
        let j = old.permutation().apply(i).unwrap();
        assert_eq!(
            new.offsets()[i] + shifts[0][j] - shifts[0][i],
            old.offsets()[i]
        );
    }
    let twice = [1, 2, 0, 1, 2, 0];
    assert_eq!(
        lift.walk(0, &twice).unwrap(),
        rebased.walk(0, &twice).unwrap()
    );
    let framed = reframed.walk(0, &twice).unwrap();
    assert_eq!(framed, rebased.walk(0, &twice).unwrap());
    let (only_frames, offsets) = lift.reframe(&frames).unwrap();
    let only_frames = IntegerConnection::new(&only_frames, offsets).unwrap();
    let conjugate = only_frames.walk(0, &[1, 2, 0]).unwrap();
    for i in 0..2 {
        let ni = frames[0].apply(i).unwrap();
        assert_eq!(
            conjugate.permutation().apply(ni),
            frames[0].apply(old.permutation().apply(i).unwrap())
        );
        assert_eq!(conjugate.offsets()[ni], old.offsets()[i]);
    }
    assert!(matches!(
        lift.rebase(&[]),
        Err(E::ShiftCount {
            expected: 3,
            actual: 0
        })
    ));
    assert!(matches!(
        lift.rebase(&[vec![0, 0], vec![], vec![0, 0]]),
        Err(E::ShiftArity { vertex: 1, .. })
    ));
    assert!(matches!(
        lift.reframe(&[]),
        Err(E::Transport(TransportError::FrameCount { .. }))
    ));
    assert!(matches!(
        lift.reframe(&[
            Permutation::identity(2),
            Permutation::identity(0),
            Permutation::identity(2)
        ]),
        Err(E::Transport(TransportError::FrameDegree { vertex: 1, .. }))
    ));
}

#[test]
fn rebase_widens_before_narrowing_and_checks_all_vertices() {
    let g = Graph::new(4, &[(0, 1), (2, 3)]).unwrap();
    let p = Projection::new(4, vec![0, 1]).unwrap();
    let c = Connection::new(
        &g,
        &p,
        g.arcs()
            .map(|(x, y)| (x, y, Permutation::identity(usize::from(x < 2)))),
    )
    .unwrap();
    let lift = IntegerConnection::new(
        &c,
        [
            (0, 1, vec![i64::MAX]),
            (1, 0, vec![-i64::MAX]),
            (2, 3, vec![]),
            (3, 2, vec![]),
        ],
    )
    .unwrap();
    // MAX + MAX - MAX is representable although the intermediate i64 sum is not.
    let same = lift
        .rebase(&[vec![i64::MAX], vec![i64::MAX], vec![], vec![]])
        .unwrap();
    assert_eq!(same.edge(0, 1).unwrap().offsets(), [i64::MAX]);
    assert!(matches!(
        lift.rebase(&[vec![1], vec![0], vec![], vec![]]),
        Err(E::Overflow)
    ));
    assert!(matches!(
        lift.rebase(&[vec![0], vec![0], vec![0], vec![]]),
        Err(E::ShiftArity { vertex: 2, .. })
    ));
    // Forward MIN fits, but its reverse cannot be represented.
    assert!(matches!(
        lift.rebase(&[vec![i64::MIN], vec![i64::MAX], vec![], vec![]]),
        Err(E::Overflow)
    ));
    let g = Graph::new(2, &[(0, 1)]).unwrap();
    let p = Projection::new(2, vec![0, 1]).unwrap();
    let c = Connection::new(
        &g,
        &p,
        g.arcs().map(|(x, y)| (x, y, Permutation::identity(1))),
    )
    .unwrap();
    let lift = IntegerConnection::new(&c, [(0, 1, vec![0]), (1, 0, vec![0])]).unwrap();
    assert!(matches!(
        lift.rebase(&[vec![i64::MIN], vec![0]]),
        Err(E::Overflow)
    ));
}
