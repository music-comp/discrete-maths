use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::{GroupError, Permutation, PermutationGroup},
    transport::{Connection, TransportError},
};

fn perm(images: &[usize]) -> Permutation {
    Permutation::new(images.to_vec()).unwrap()
}

fn fixture() -> (Graph, Projection, Vec<(usize, usize, Permutation)>) {
    let graph = Graph::new(5, &[(0, 1), (0, 2), (1, 2), (0, 3), (0, 4), (3, 4)]).unwrap();
    let projection = Projection::new(5, (0..5).flat_map(|v| [v; 3]).collect()).unwrap();
    let id = Permutation::identity(3);
    let a = perm(&[1, 0, 2]);
    let b = perm(&[0, 2, 1]);
    let maps = vec![
        (0, 1, id.clone()),
        (1, 0, id.clone()),
        (0, 2, id.clone()),
        (2, 0, id.clone()),
        (0, 3, id.clone()),
        (3, 0, id.clone()),
        (0, 4, id.clone()),
        (4, 0, id),
        (1, 2, a.clone()),
        (2, 1, a),
        (3, 4, b.clone()),
        (4, 3, b),
    ];
    (graph, projection, maps)
}

fn conjugate_pointwise(frame: &Permutation, map: &Permutation) -> Vec<usize> {
    let mut result = vec![0; frame.degree()];
    for (old, &new) in frame.images().iter().enumerate() {
        result[new] = frame.images()[map.images()[old]];
    }
    result
}

fn assert_same_group(a: &PermutationGroup, b: &PermutationGroup) {
    assert_eq!(a.order(), b.order());
    assert!(a.elements().iter().all(|p| b.contains(p)));
}

fn cycle_lengths(p: &Permutation) -> Vec<usize> {
    let mut seen = vec![false; p.degree()];
    let mut lengths = Vec::new();
    for start in 0..p.degree() {
        if !seen[start] {
            let mut v = start;
            let mut length = 0;
            while !seen[v] {
                seen[v] = true;
                length += 1;
                v = p.images()[v];
            }
            lengths.push(length);
        }
    }
    lengths.sort_unstable();
    lengths
}

#[test]
fn ordered_loops_and_complete_closure() {
    let (graph, projection, maps) = fixture();
    let connection = Connection::new(&graph, &projection, maps).unwrap();
    let basis = CycleBasis::new(&graph, None).unwrap();
    assert_eq!(connection.loop_map(0, &[]).unwrap().images(), [0, 1, 2]);
    assert_eq!(
        connection.loop_map(0, &[1, 2, 0]).unwrap().images(),
        [1, 0, 2]
    );
    assert_eq!(
        connection.loop_map(0, &[3, 4, 0]).unwrap().images(),
        [0, 2, 1]
    );
    assert_eq!(
        connection
            .loop_map(0, &[1, 2, 0, 3, 4, 0])
            .unwrap()
            .images(),
        [2, 0, 1]
    );
    assert_eq!(
        connection
            .loop_map(0, &[3, 4, 0, 1, 2, 0])
            .unwrap()
            .images(),
        [1, 2, 0]
    );
    let word = [1, 2, 0, 3, 4, 0, 2, 1, 0, 4, 3, 0];
    assert_eq!(basis.counts(0, &word).unwrap(), [0; 6]);
    assert_eq!(connection.loop_map(0, &word).unwrap().images(), [1, 2, 0]);
    assert!(matches!(
        connection.holonomy(&basis, 0, 5),
        Err(TransportError::Group(GroupError::LimitExceeded {
            limit: 5
        }))
    ));
    assert!(matches!(
        connection.holonomy(&basis, 0, 0),
        Err(TransportError::Group(GroupError::LimitExceeded {
            limit: 0
        }))
    ));
    let group = connection.holonomy(&basis, 0, 6).unwrap();
    assert_eq!(group.order(), 6);
    for expected in [
        [0, 1, 2],
        [1, 0, 2],
        [0, 2, 1],
        [2, 0, 1],
        [1, 2, 0],
        [2, 1, 0],
    ] {
        assert!(group.contains(&perm(&expected)));
    }
}

#[test]
fn frames_and_tree_changes() {
    let (graph, projection, maps) = fixture();
    let connection = Connection::new(&graph, &projection, maps).unwrap();
    let basis = CycleBasis::new(&graph, None).unwrap();
    let frames = [
        perm(&[1, 2, 0]),
        perm(&[1, 0, 2]),
        perm(&[0, 2, 1]),
        Permutation::identity(3),
        perm(&[2, 1, 0]),
    ];
    let changed = connection.reframe(&frames).unwrap();
    assert!(std::ptr::eq(changed.graph(), &graph));
    assert!(std::ptr::eq(changed.projection(), &projection));
    assert_eq!(changed.edge(0, 1).unwrap().images(), [2, 1, 0]);
    assert_eq!(changed.edge(1, 2).unwrap().images(), [0, 2, 1]);
    let original_loop = connection.loop_map(0, &[1, 2, 0]).unwrap();
    let changed_loop = changed.loop_map(0, &[1, 2, 0]).unwrap();
    assert_eq!(changed_loop.images(), [0, 2, 1]);
    assert_eq!(
        changed_loop.images(),
        conjugate_pointwise(&frames[0], &original_loop)
    );
    assert_eq!(cycle_lengths(&changed_loop), cycle_lengths(&original_loop));
    let inverse_frames: Vec<_> = frames.iter().map(Permutation::inverse).collect();
    let restored = changed.reframe(&inverse_frames).unwrap();
    for (x, y) in graph.arcs() {
        assert_eq!(restored.edge(x, y), connection.edge(x, y));
    }
    let flat_frames = connection.tree_frames(&basis).unwrap();
    let flat = connection.reframe(&flat_frames).unwrap();
    for &(x, y) in basis.forest() {
        assert_eq!(flat.edge(x, y).unwrap(), &Permutation::identity(3));
        assert_eq!(flat.edge(y, x).unwrap(), &Permutation::identity(3));
    }
    let alternate = CycleBasis::new(&graph, Some(2)).unwrap();
    let alternate_frames = connection.tree_frames(&alternate).unwrap();
    let alternate_flat = connection.reframe(&alternate_frames).unwrap();
    for &(x, y) in alternate.forest() {
        assert_eq!(
            alternate_flat.edge(x, y).unwrap(),
            &Permutation::identity(3)
        );
        assert_eq!(
            alternate_flat.edge(y, x).unwrap(),
            &Permutation::identity(3)
        );
    }
    let at_zero = connection.holonomy(&basis, 0, 6).unwrap();
    let at_two = connection.holonomy(&alternate, 2, 6).unwrap();
    let path = connection.walk(0, &[1, 2]).unwrap();
    for h in at_zero.elements() {
        assert!(at_two.contains(&perm(&conjugate_pointwise(&path, h))));
    }
    assert_eq!(at_zero.order(), at_two.order());
    for h in at_two.elements() {
        assert!(at_zero.contains(&perm(&conjugate_pointwise(&path.inverse(), h))));
    }
    let back_at_zero: Vec<_> = at_two
        .elements()
        .iter()
        .map(|h| perm(&conjugate_pointwise(&path.inverse(), h)))
        .collect();
    let transported = PermutationGroup::new(3, &back_at_zero, 6).unwrap();
    assert_same_group(&at_zero, &transported);
    for (index, &(x, _)) in alternate.chords().iter().enumerate() {
        assert_eq!(alternate.root(x).unwrap(), 2);
        let walk = alternate.walk(index).unwrap();
        let old = connection.loop_map(walk[0], &walk[1..]).unwrap();
        let new = alternate_flat.loop_map(walk[0], &walk[1..]).unwrap();
        assert_eq!(
            new.images(),
            conjugate_pointwise(&alternate_frames[2], &old)
        );
    }
    assert_eq!(connection.edge(0, 1).unwrap().images(), [0, 1, 2]);
}

#[test]
fn components_empty_fibres_and_validation_order() {
    let empty = Graph::new(0, &[]).unwrap();
    let empty_projection = Projection::new(0, vec![]).unwrap();
    let empty_connection = Connection::new(&empty, &empty_projection, []).unwrap();
    let empty_basis = CycleBasis::new(&empty, None).unwrap();
    assert!(
        empty_connection
            .tree_frames(&empty_basis)
            .unwrap()
            .is_empty()
    );
    assert!(empty_connection.reframe(&[]).is_ok());
    assert!(matches!(
        empty_connection.holonomy(&empty_basis, 0, 1),
        Err(TransportError::InvalidVertex { .. })
    ));

    let graph = Graph::new(7, &[(0, 1), (2, 3), (4, 5)]).unwrap();
    let projection = Projection::new(7, vec![2, 3, 2, 3, 2, 3, 4, 5, 6, 6]).unwrap();
    let three = perm(&[2, 0, 1]);
    let one = Permutation::identity(1);
    let zero = Permutation::identity(0);
    let connection = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, zero.clone()),
            (1, 0, zero),
            (2, 3, three.clone()),
            (3, 2, three.inverse()),
            (4, 5, one.clone()),
            (5, 4, one),
        ],
    )
    .unwrap();
    let basis = CycleBasis::new(&graph, None).unwrap();
    let frames = connection.tree_frames(&basis).unwrap();
    assert_eq!(frames[0].degree(), 0);
    assert_eq!(frames[3].images(), [1, 2, 0]);
    assert_eq!(frames[6].degree(), 2);
    let flat = connection.reframe(&frames).unwrap();
    for &(x, y) in basis.forest() {
        let identity = Permutation::identity(projection.fibre(x).unwrap().len());
        assert_eq!(flat.edge(x, y).unwrap(), &identity);
        assert_eq!(flat.edge(y, x).unwrap(), &identity);
    }
    assert_eq!(connection.loop_map(0, &[]).unwrap().degree(), 0);
    for root in [0, 2, 4, 6] {
        let group = connection.holonomy(&basis, root, 1).unwrap();
        assert_eq!(group.order(), 1);
        assert_eq!(
            group.elements()[0].degree(),
            projection.fibre(root).unwrap().len()
        );
        assert!(matches!(
            connection.holonomy(&basis, root, 0),
            Err(TransportError::Group(GroupError::LimitExceeded {
                limit: 0
            }))
        ));
    }
    assert!(matches!(
        connection.reframe(&[]),
        Err(TransportError::FrameCount {
            expected: 7,
            actual: 0
        })
    ));
    let mut bad = frames.clone();
    bad.push(Permutation::identity(0));
    assert!(matches!(
        connection.reframe(&bad),
        Err(TransportError::FrameCount { .. })
    ));
    bad.pop();
    bad[6] = Permutation::identity(1);
    assert!(matches!(
        connection.reframe(&bad),
        Err(TransportError::FrameDegree {
            vertex: 6,
            expected: 2,
            actual: 1
        })
    ));
    bad[0] = Permutation::identity(1);
    assert!(matches!(
        connection.reframe(&bad),
        Err(TransportError::FrameDegree {
            vertex: 0,
            expected: 0,
            actual: 1
        })
    ));
    let clone = graph.clone();
    let foreign = CycleBasis::new(&clone, None).unwrap();
    assert!(matches!(
        connection.tree_frames(&foreign),
        Err(TransportError::GraphMismatch)
    ));
    assert!(matches!(
        connection.holonomy(&foreign, usize::MAX, 0),
        Err(TransportError::GraphMismatch)
    ));
    assert!(matches!(
        connection.holonomy(&basis, usize::MAX, 0),
        Err(TransportError::InvalidVertex { .. })
    ));
    assert!(matches!(
        connection.holonomy(&basis, 3, 0),
        Err(TransportError::NotRoot { vertex: 3 })
    ));
    assert!(matches!(
        connection.loop_map(99, &[]),
        Err(TransportError::InvalidVertex { .. })
    ));
    assert!(matches!(
        connection.loop_map(2, &[3]),
        Err(TransportError::OpenWalk { start: 2, end: 3 })
    ));
    assert!(matches!(
        connection.loop_map(2, &[3, 4]),
        Err(TransportError::Nonedge { from: 3, to: 4 })
    ));
    assert!(matches!(
        connection.loop_map(2, &[3, 3]),
        Err(TransportError::Loop { vertex: 3 })
    ));
    assert!(matches!(
        connection.loop_map(2, &[3, 99]),
        Err(TransportError::InvalidVertex { vertex: 99, .. })
    ));
}
