use music_comp_discrete_maths::graph::{CycleBasis, CycleError, Graph};

#[test]
fn forest_roots_and_based_walks() {
    let graph = Graph::new(8, &[(0, 1), (1, 2), (2, 3), (3, 1), (4, 5), (5, 6), (6, 4)]).unwrap();
    let basis = CycleBasis::new(&graph, Some(0)).unwrap();
    assert!(std::ptr::eq(basis.graph(), &graph));
    assert_eq!(basis.roots(), [0, 4, 7]);
    assert_eq!(basis.forest(), [(0, 1), (1, 2), (1, 3), (4, 5), (4, 6)]);
    assert_eq!(basis.chords(), [(2, 3), (5, 6)]);
    assert_eq!(basis.root(3), Ok(0));
    assert_eq!(basis.root(7), Ok(7));
    assert!(matches!(
        basis.root(8),
        Err(CycleError::InvalidVertex { .. })
    ));
    assert_eq!(basis.walk(0).unwrap(), [0, 1, 2, 3, 1, 0]);
    assert_eq!(basis.walk(1).unwrap(), [4, 5, 6, 4]);
    assert!(matches!(
        basis.walk(2),
        Err(CycleError::InvalidCycle { .. })
    ));
    let expected = [vec![0, 1, -1, 1, 0, 0, 0], vec![0, 0, 0, 0, 1, -1, 1]];
    for (index, expected) in expected.iter().enumerate() {
        let walk = basis.walk(index).unwrap();
        let counts = basis.counts(walk[0], &walk[1..]).unwrap();
        assert_eq!(&counts, expected);
        assert_eq!(basis.boundary(&counts).unwrap(), [0; 8]);
        let mut unit = [0, 0];
        unit[index] = 1;
        assert_eq!(basis.coordinates(&counts).unwrap(), unit);
        assert_eq!(basis.reconstruct(&unit).unwrap(), counts);
    }
    let alternate = CycleBasis::new(&graph, Some(6)).unwrap();
    assert_eq!(alternate.roots(), [6, 0, 7]);
    assert_eq!(alternate.root(4), Ok(6));
    assert_eq!(alternate.walk(0).unwrap(), [0, 1, 2, 3, 1, 0]);
}

#[test]
fn empty_forest_and_isolates() {
    let empty = Graph::new(0, &[]).unwrap();
    let basis = CycleBasis::new(&empty, None).unwrap();
    assert!(basis.roots().is_empty());
    assert!(basis.reconstruct(&[]).unwrap().is_empty());
    assert!(CycleBasis::new(&empty, Some(0)).is_err());
    assert!(basis.counts(0, &[]).is_err());
    let graph = Graph::new(5, &[(0, 1), (1, 2), (3, 4)]).unwrap();
    let basis = CycleBasis::new(&graph, Some(2)).unwrap();
    assert_eq!(basis.roots(), [2, 3]);
    assert!(basis.chords().is_empty());
    assert_eq!(basis.reconstruct(&[]).unwrap(), [0, 0, 0]);
    assert_eq!(basis.counts(4, &[]).unwrap(), [0, 0, 0]);
}

#[test]
fn signed_walks_and_invalid_inputs() {
    let graph = Graph::new(4, &[(0, 1), (1, 2), (0, 2), (2, 3)]).unwrap();
    let basis = CycleBasis::new(&graph, None).unwrap();
    let forward = basis.counts(0, &[1, 2, 0, 1, 2, 0]).unwrap();
    let reverse = basis.counts(0, &[2, 1, 0, 2, 1, 0]).unwrap();
    assert_eq!(forward, [2, -2, 2, 0]);
    assert_eq!(reverse, [-2, 2, -2, 0]);
    assert_eq!(basis.counts(0, &[1, 2, 3, 2, 1, 0]).unwrap(), [0; 4]);
    assert_eq!(basis.counts(0, &[]).unwrap(), [0; 4]);
    assert_eq!(basis.boundary(&[3, 4, -2, 1]).unwrap(), [-7, 5, 1, 1]);
    assert!(matches!(
        basis.counts(0, &[0]),
        Err(CycleError::Loop { .. })
    ));
    assert!(matches!(
        basis.counts(0, &[3]),
        Err(CycleError::Nonedge { .. })
    ));
    assert!(matches!(
        basis.counts(0, &[4]),
        Err(CycleError::InvalidVertex { .. })
    ));
    assert!(matches!(
        basis.counts(0, &[1]),
        Err(CycleError::OpenWalk { .. })
    ));
    assert!(matches!(
        basis.coordinates(&[1, 0, 0, 0]),
        Err(CycleError::NonzeroBoundary {
            vertex: 0,
            value: -1
        })
    ));
    assert!(matches!(
        basis.boundary(&[]),
        Err(CycleError::Length { .. })
    ));
    assert!(matches!(
        basis.reconstruct(&[]),
        Err(CycleError::Length { .. })
    ));
}

#[test]
fn wide_arithmetic_and_cancellation() {
    let graph = Graph::new(
        6,
        &[
            (0, 1),
            (0, 2),
            (1, 3),
            (1, 4),
            (1, 5),
            (2, 3),
            (2, 4),
            (2, 5),
        ],
    )
    .unwrap();
    let basis = CycleBasis::new(&graph, None).unwrap();
    let max = i64::MAX;
    let values = [-max, max, -max, -max, max, max, max, -max];
    assert_eq!(basis.reconstruct(&[max, max, -max]).unwrap(), values);
    assert_eq!(basis.boundary(&values).unwrap(), [0; 6]);
    assert_eq!(basis.coordinates(&values).unwrap(), [max, max, -max]);
    assert_eq!(
        basis.reconstruct(&[max, max, max]),
        Err(CycleError::Overflow)
    );
    let triangle = Graph::new(3, &[(0, 1), (0, 2), (1, 2)]).unwrap();
    let basis = CycleBasis::new(&triangle, None).unwrap();
    assert_eq!(basis.reconstruct(&[i64::MIN]), Err(CycleError::Overflow));
    assert_eq!(
        basis.boundary(&[i64::MIN, 0, 0]).unwrap(),
        [1i128 << 63, -(1i128 << 63), 0]
    );
    assert_eq!(
        basis.reconstruct(&[i64::MAX]).unwrap(),
        [i64::MAX, -i64::MAX, i64::MAX]
    );
}

#[test]
fn deep_tree_is_iterative() {
    let n = 30_000;
    let mut edges: Vec<_> = (0..n - 1).map(|v| (v, v + 1)).collect();
    edges.push((0, n - 1));
    let graph = Graph::new(n, &edges).unwrap();
    let basis = CycleBasis::new(&graph, None).unwrap();
    assert_eq!(basis.forest().len(), n - 1);
    let walk = basis.walk(0).unwrap();
    assert_eq!(walk.first(), walk.last());
    let counts = basis.counts(walk[0], &walk[1..]).unwrap();
    assert_eq!(basis.coordinates(&counts).unwrap(), [1]);
    assert_eq!(basis.reconstruct(&[1]).unwrap(), counts);
}
