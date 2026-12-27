//! Public checks for directed fibre transport.

use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{Connection, TransportError},
};

fn triangle() -> (Graph, Projection, Vec<(usize, usize, Permutation)>) {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)]).unwrap();
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2, 0, 1, 2]).unwrap();
    let a = Permutation::new(vec![1, 0, 2]).unwrap();
    let b = Permutation::new(vec![1, 2, 0]).unwrap();
    let c = Permutation::new(vec![0, 2, 1]).unwrap();
    let maps = vec![
        (0, 1, a.clone()),
        (1, 0, a.inverse()),
        (1, 2, b.clone()),
        (2, 1, b.inverse()),
        (0, 2, c.clone()),
        (2, 0, c.inverse()),
    ];
    (graph, projection, maps)
}

#[test]
fn s1_checked_maps() {
    let (g, p, maps) = triangle();
    let construct = |m| Connection::new(&g, &p, m).map(|_| ());
    let wrong_base = Projection::new(2, vec![]).unwrap();
    assert!(matches!(
        Connection::new(&g, &wrong_base, []),
        Err(TransportError::BaseCount { .. })
    ));
    assert!(Permutation::new(vec![0, 0]).is_err());
    assert!(Permutation::new(vec![0, 2]).is_err());
    let mut bad = maps.clone();
    bad.push((3, 0, Permutation::identity(3)));
    assert!(matches!(
        construct(bad),
        Err(TransportError::InvalidVertex { vertex: 3, .. })
    ));
    let mut bad = maps.clone();
    bad.push((0, 0, Permutation::identity(3)));
    assert!(matches!(construct(bad), Err(TransportError::Loop { .. })));
    let sparse = Graph::new(3, &[(0, 1)]).unwrap();
    assert!(matches!(
        Connection::new(&sparse, &p, [(0, 2, Permutation::identity(3))]),
        Err(TransportError::Nonedge { .. })
    ));
    let mut bad = maps.clone();
    bad.push(maps[0].clone());
    assert!(matches!(
        construct(bad),
        Err(TransportError::Duplicate { .. })
    ));
    let mut bad = maps.clone();
    bad.pop();
    assert!(matches!(
        construct(bad),
        Err(TransportError::Missing { from: 2, to: 0 })
    ));
    let mut bad = maps.clone();
    bad[0].2 = Permutation::identity(2);
    assert!(matches!(
        construct(bad),
        Err(TransportError::Degree {
            expected: 3,
            actual: 2,
            ..
        })
    ));
    let mut bad = maps.clone();
    bad[2].2 = Permutation::identity(3);
    assert!(matches!(
        construct(bad),
        Err(TransportError::InconsistentInverse { from: 1, to: 2 })
    ));
    let unequal = Projection::new(3, vec![0, 0, 1, 2]).unwrap();
    assert!(matches!(
        Connection::new(&g, &unequal, [(0, 1, Permutation::identity(2))]),
        Err(TransportError::UnequalFibres {
            source: 2,
            target: 1,
            ..
        })
    ));
    assert!(construct(maps).is_ok());
}

#[test]
fn s2_sizes_and_boundaries() {
    let empty = Graph::new(0, &[]).unwrap();
    let p = Projection::new(0, vec![]).unwrap();
    let c = Connection::new(&empty, &p, []).unwrap();
    assert!(c.walk(0, &[]).is_err());
    assert!(c.lift(0, &[]).is_err());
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
    assert_eq!(c.walk(0, &[1, 0]).unwrap().degree(), 0);
    assert_eq!(c.walk(1, &[]).unwrap().degree(), 0);
    assert_eq!(c.walk(6, &[]).unwrap().images(), [0, 1]);
    assert_eq!(c.lift(0, &[3]).unwrap(), [0, 9]);
    assert_eq!(c.lift(4, &[3]).unwrap(), [4, 2]);
    assert!(std::ptr::eq(c.graph(), &g));
    assert!(std::ptr::eq(c.projection(), &p));
    assert!(matches!(
        c.edge(usize::MAX, 0),
        Err(TransportError::InvalidVertex { .. })
    ));
    assert!(matches!(c.edge(6, 5), Err(TransportError::Nonedge { .. })));
    assert!(matches!(c.edge(6, 6), Err(TransportError::Loop { .. })));
}

#[test]
fn s3_walk_order_and_joins() {
    let (g, p, maps) = triangle();
    let c = Connection::new(&g, &p, maps).unwrap();
    // Literal arrays computed by following each input rank through a then b.
    let ab = [2, 1, 0];
    let ba = [0, 2, 1];
    assert_ne!(ab, ba);
    assert_eq!(c.walk(0, &[1, 2]).unwrap().images(), ab);
    assert_ne!(c.walk(0, &[1, 2]).unwrap().images(), ba);
    assert_eq!(c.walk(0, &[]).unwrap().images(), [0, 1, 2]);
    assert_eq!(c.walk(0, &[1, 2, 1, 0]).unwrap().images(), [0, 1, 2]);
    assert_eq!(c.walk(0, &[1, 0, 1, 0, 1, 2]).unwrap().images(), ab);
    assert_eq!(c.join(0, &[1], 1, &[2]).unwrap().images(), ab);
    assert_eq!(c.join(0, &[], 0, &[1, 2]).unwrap().images(), ab);
    assert!(matches!(
        c.join(0, &[1], 2, &[]),
        Err(TransportError::JoinMismatch {
            expected: 1,
            actual: 2
        })
    ));
    assert!(c.join(0, &[1], 1, &[1]).is_err());
    assert!(c.walk(3, &[]).is_err());
    assert!(c.walk(0, &[1, 3]).is_err());
    assert!(c.walk(0, &[1, 1]).is_err());
}

#[test]
fn s4_lift_interleaved_ids() {
    let (g, p, maps) = triangle();
    let c = Connection::new(&g, &p, maps).unwrap();
    assert_eq!(c.lift(0, &[]).unwrap(), [0]);
    assert_eq!(c.lift(0, &[1, 2]).unwrap(), [0, 4, 8]);
    assert_eq!(c.lift(3, &[1, 2]).unwrap(), [3, 1, 5]);
    for state in 0..p.state_count() {
        let start = p.project(state).unwrap();
        let next = (start + 1) % 3;
        let last = (start + 2) % 3;
        let lifted = c.lift(state, &[next, last, start]).unwrap();
        assert_eq!(
            lifted
                .iter()
                .map(|&s| p.project(s).unwrap())
                .collect::<Vec<_>>(),
            [start, next, last, start]
        );
        assert_eq!(c.lift(lifted[1], &[start]).unwrap()[1], state);
    }
    assert!(c.lift(9, &[]).is_err());
    assert!(c.lift(0, &[1, 2, 2]).is_err());
    assert!(c.lift(0, &[1, 99]).is_err());
}

#[test]
fn s5_target_comparison_and_music() {
    let (g, p, maps) = triangle();
    let c = Connection::new(&g, &p, maps).unwrap();
    // On target 2, direct arrivals [0,2,1] are sent to indirect [2,1,0].
    let comparison = c.compare(0, &[1, 2], &[2]).unwrap();
    assert_eq!(comparison.images(), [2, 0, 1]);
    for (second, first) in [(0, 2), (2, 1), (1, 0)] {
        assert_eq!(comparison.apply(second), Some(first));
    }
    assert_eq!(c.compare(0, &[2], &[1, 2]).unwrap(), comparison.inverse());
    assert_eq!(c.compare(0, &[], &[1, 0]).unwrap().images(), [0, 1, 2]);
    assert!(c.compare(0, &[1], &[2]).is_err());
    assert!(c.compare(0, &[1, 1], &[]).is_err());
    let identity = (0..3).flat_map(|from| {
        (0..3)
            .filter(move |&to| to != from)
            .map(move |to| (from, to, Permutation::identity(3)))
    });
    let fixed = Connection::new(&g, &p, identity).unwrap();
    assert_eq!(fixed.compare(0, &[1, 2], &[2]).unwrap().images(), [0, 1, 2]);
    // C major to G major via F major changes the chosen G voicing.
    let g_voicings = [[47, 55, 62], [50, 55, 59], [55, 59, 62]];
    assert_eq!(g_voicings[c.lift(0, &[1, 2]).unwrap()[2] / 3], [55, 59, 62]);
    assert_eq!(g_voicings[c.lift(0, &[2]).unwrap()[1] / 3], [47, 55, 62]);
}
