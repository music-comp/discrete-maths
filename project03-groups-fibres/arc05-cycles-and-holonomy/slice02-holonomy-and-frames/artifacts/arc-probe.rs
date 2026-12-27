//! Independent Arc05 composition client, prepared before the final Slice02 pin.
//! All pointwise permutation, cycle-type and edge-count oracles are local.
//! Compile and run only after the coordinator activates the final pinned review.

use std::collections::BTreeSet;

use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::{Permutation, PermutationGroup},
    transport::{Connection, TransportError},
};

type Map = [usize; 4];
const ID: Map = [0, 1, 2, 3];
const A: Map = [1, 0, 2, 3];
const B: Map = [0, 2, 1, 3];
// Order three makes conjugation in the wrong direction observable as well.
const Q: Map = [0, 3, 1, 2];
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (0, 4), (1, 2), (3, 4)];

fn compose(left: Map, right: Map) -> Map {
    right.map(|point| left[point])
}

fn inverse(map: Map) -> Map {
    let mut result = ID;
    for (point, image) in map.into_iter().enumerate() {
        result[image] = point;
    }
    result
}

fn conjugate(frame: Map, map: Map) -> Map {
    compose(frame, compose(map, inverse(frame)))
}

fn permutation(map: Map) -> Permutation {
    Permutation::new(map.to_vec()).expect("the explicit fixture is a permutation")
}

// The 0→1 stem has q. Its following edge cancels q and supplies a.
// Thus the returns 0,1,2,0 and 0,3,4,0 are a and b respectively.
fn edge_map(from: usize, to: usize) -> Map {
    let map = match (from.min(to), from.max(to)) {
        (0, 1) => Q,
        (1, 2) => compose(A, inverse(Q)),
        (3, 4) => B,
        edge if EDGES.contains(&edge) => ID,
        edge => panic!("nonedge in independent fixture: {edge:?}"),
    };
    if from < to { map } else { inverse(map) }
}

fn walk_map(walk: &[usize]) -> Map {
    walk.windows(2)
        .fold(ID, |map, edge| compose(edge_map(edge[0], edge[1]), map))
}

fn counts(walk: &[usize]) -> Vec<i64> {
    let mut result = vec![0; EDGES.len()];
    for step in walk.windows(2) {
        let edge = (step[0].min(step[1]), step[0].max(step[1]));
        let index = EDGES
            .iter()
            .position(|&candidate| candidate == edge)
            .unwrap();
        result[index] += if step[0] < step[1] { 1 } else { -1 };
    }
    result
}

fn concatenate(walks: &[&[usize]]) -> Vec<usize> {
    let mut result = vec![walks[0][0]];
    for walk in walks {
        assert_eq!(result.last(), walk.first());
        result.extend_from_slice(&walk[1..]);
    }
    result
}

fn cycle_type(map: Map) -> Vec<usize> {
    let mut seen = [false; 4];
    let mut result = Vec::new();
    for first in 0..4 {
        if seen[first] {
            continue;
        }
        let mut next = first;
        let mut length = 0;
        while !seen[next] {
            seen[next] = true;
            length += 1;
            next = map[next];
        }
        result.push(length);
    }
    result.sort_unstable();
    result
}

fn stabilizer(fixed: usize) -> BTreeSet<Map> {
    let mut result = BTreeSet::new();
    // Enumerate the 4! pointwise bijections directly, without library closure.
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let map = [a, b, c, d];
                    if map[fixed] == fixed && BTreeSet::from(map).len() == 4 {
                        result.insert(map);
                    }
                }
            }
        }
    }
    assert_eq!(result.len(), 6);
    result
}

fn elements(group: &PermutationGroup) -> BTreeSet<Map> {
    group
        .elements()
        .iter()
        .map(|p| p.images().try_into().unwrap())
        .collect()
}

fn main() {
    let graph = Graph::new(5, &EDGES).unwrap();
    let projection = Projection::new(5, (0..5).cycle().take(20).collect()).unwrap();
    let connection = Connection::new(
        &graph,
        &projection,
        graph
            .arcs()
            .map(|(from, to)| (from, to, permutation(edge_map(from, to)))),
    )
    .unwrap();
    let first = CycleBasis::new(&graph, Some(0)).unwrap();
    let second = CycleBasis::new(&graph, Some(1)).unwrap();
    let normalized_tree = |basis: &CycleBasis<'_>| {
        basis
            .forest()
            .iter()
            .map(|&(a, b)| (a.min(b), a.max(b)))
            .collect::<BTreeSet<_>>()
    };
    assert_ne!(normalized_tree(&first), normalized_tree(&second));

    let alpha = [0, 1, 2, 0];
    let beta = [0, 3, 4, 0];
    let alpha_back: Vec<_> = alpha.iter().rev().copied().collect();
    let beta_back: Vec<_> = beta.iter().rev().copied().collect();
    let ab = concatenate(&[&alpha, &beta]);
    let ba = concatenate(&[&beta, &alpha]);
    let commutator = concatenate(&[&alpha, &beta, &alpha_back, &beta_back]);
    assert_eq!(walk_map(&alpha), A);
    assert_eq!(walk_map(&beta), B);
    assert_ne!(walk_map(&ab), walk_map(&ba));
    assert_eq!(counts(&ab), counts(&ba));
    assert_eq!(counts(&commutator), vec![0; EDGES.len()]);
    assert_ne!(walk_map(&commutator), ID);
    assert_eq!(cycle_type(walk_map(&commutator)), [1, 3]);

    for route in [
        &alpha[..],
        &beta,
        &alpha_back,
        &beta_back,
        &ab,
        &ba,
        &commutator,
    ] {
        assert_eq!(
            connection.loop_map(0, &route[1..]).unwrap().images(),
            walk_map(route)
        );
        for basis in [&first, &second] {
            let flow = basis.counts(0, &route[1..]).unwrap();
            assert_eq!(flow, counts(route));
            assert_eq!(
                basis
                    .reconstruct(&basis.coordinates(&flow).unwrap())
                    .unwrap(),
                flow
            );
        }
    }

    let home = stabilizer(3);
    let away = stabilizer(2);
    assert_ne!(home, away);
    assert_eq!(
        home.iter()
            .map(|&g| conjugate(Q, g))
            .collect::<BTreeSet<_>>(),
        away
    );
    assert_eq!(connection.walk(0, &[1]).unwrap().images(), Q);

    assert_ne!(conjugate(Q, A), conjugate(inverse(Q), A));

    // Holonomy accepts only the basis's actual component root. Compare the
    // second tree at base 0 by transporting its root group back along 1→0.
    for (basis, base, nonroot, expected, path) in [
        (&first, 0, 1, &home, &[0][..]),
        (&second, 1, 0, &away, &[0, 1][..]),
    ] {
        let group = elements(&connection.holonomy(basis, base, 6).unwrap());
        assert_eq!(&group, expected);
        let path_map: Map = connection
            .walk(0, &path[1..])
            .unwrap()
            .images()
            .try_into()
            .unwrap();
        assert_eq!(path_map, walk_map(path));
        let at_home: BTreeSet<_> = group
            .iter()
            .map(|&g| conjugate(inverse(path_map), g))
            .collect();
        assert_eq!(at_home, home);
        assert!(matches!(
            connection.holonomy(basis, nonroot, 6),
            Err(TransportError::NotRoot { vertex }) if vertex == nonroot
        ));
        assert!(connection.holonomy(basis, base, 5).is_err());
        assert!(connection.holonomy(basis, base, 0).is_err());
        for j in 0..basis.chords().len() {
            let route = basis.walk(j).unwrap();
            assert_eq!(
                connection.loop_map(route[0], &route[1..]).unwrap().images(),
                walk_map(&route)
            );
        }
        let frames = connection.tree_frames(basis).unwrap();
        let flat = connection.reframe(&frames).unwrap();
        for &(a, b) in basis.forest() {
            assert_eq!(flat.edge(a, b).unwrap().images(), ID);
            assert_eq!(flat.edge(b, a).unwrap().images(), ID);
        }
        let frame: Map = frames[base].images().try_into().unwrap();
        let transformed: BTreeSet<_> = expected.iter().map(|&g| conjugate(frame, g)).collect();
        assert_eq!(
            elements(&flat.holonomy(basis, base, 6).unwrap()),
            transformed
        );
        for j in 0..basis.chords().len() {
            let route = basis.walk(j).unwrap();
            let expected = conjugate(frame, walk_map(&route));
            assert_eq!(flat.loop_map(base, &route[1..]).unwrap().images(), expected);
            assert_eq!(cycle_type(expected), cycle_type(walk_map(&route)));
        }
    }

    // Variable frames include noncommuting 3- and 4-cycles. Every directed
    // edge and complete return is checked without library composition.
    let local = [B, Q, [1, 2, 0, 3], [1, 2, 3, 0], A];
    let changed = connection.reframe(&local.map(permutation)).unwrap();
    for (a, b) in graph.arcs() {
        assert_eq!(
            changed.edge(a, b).unwrap().images(),
            compose(local[b], compose(edge_map(a, b), inverse(local[a])))
        );
    }
    for route in [&ab, &ba, &commutator] {
        let expected = conjugate(local[0], walk_map(route));
        assert_eq!(changed.loop_map(0, &route[1..]).unwrap().images(), expected);
        assert_eq!(cycle_type(expected), cycle_type(walk_map(route)));
    }
    println!(
        "two distinct trees; proper non-normal S3 subgroups fixing sheets 3 and 2; \
         nontrivial root conjugator; pointwise frames; order-sensitive returns; \
         commutator signed counts zero and return {:?}",
        walk_map(&commutator)
    );
}
