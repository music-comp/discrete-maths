//! Independent holonomy oracle. Expected groups come from reachability in
//! (base vertex, full pointwise permutation), without fundamental cycles.
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::Permutation,
    transport::Connection,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Maps = BTreeMap<(usize, usize), Vec<usize>>;

fn identity(degree: usize) -> Vec<usize> {
    (0..degree).collect()
}
fn compose(left: &[usize], right: &[usize]) -> Vec<usize> {
    right.iter().map(|&v| left[v]).collect()
}
fn inverse(map: &[usize]) -> Vec<usize> {
    let mut result = vec![0; map.len()];
    for (from, &to) in map.iter().enumerate() {
        result[to] = from;
    }
    result
}
fn trace(start: usize, destinations: &[usize], degree: usize, maps: &Maps) -> Vec<usize> {
    // Follow each sheet separately: no production compose calls in the oracle.
    (0..degree)
        .map(|mut sheet| {
            let mut vertex = start;
            for &next in destinations {
                sheet = maps[&(vertex, next)][sheet];
                vertex = next;
            }
            sheet
        })
        .collect()
}
fn expected_group(graph: &Graph, maps: &Maps, root: usize, degree: usize) -> BTreeSet<Vec<usize>> {
    let start = (root, identity(degree));
    let mut seen = BTreeSet::from([start.clone()]);
    let mut queue = VecDeque::from([start]);
    while let Some((vertex, map)) = queue.pop_front() {
        for &next in graph.neighbors(vertex).unwrap() {
            let state = (next, compose(&maps[&(vertex, next)], &map));
            if seen.insert(state.clone()) {
                queue.push_back(state);
            }
        }
    }
    seen.into_iter()
        .filter_map(|(v, map)| (v == root).then_some(map))
        .collect()
}
fn expected_frames(
    graph: &Graph,
    maps: &Maps,
    roots: &[usize],
    degrees: &[usize],
) -> Vec<Vec<usize>> {
    let mut frames: Vec<Option<Vec<usize>>> = vec![None; graph.vertex_count()];
    for &root in roots {
        frames[root] = Some(identity(degrees[root]));
        let mut queue = VecDeque::from([root]);
        while let Some(v) = queue.pop_front() {
            for &w in graph.neighbors(v).unwrap() {
                if frames[w].is_none() {
                    frames[w] = Some(compose(
                        frames[v].as_ref().unwrap(),
                        &inverse(&maps[&(v, w)]),
                    ));
                    queue.push_back(w);
                }
            }
        }
    }
    frames.into_iter().map(Option::unwrap).collect()
}

fn connection<'a>(graph: &'a Graph, projection: &'a Projection, maps: &Maps) -> Connection<'a> {
    Connection::new(
        graph,
        projection,
        maps.iter()
            .map(|(&(a, b), p)| (a, b, Permutation::new(p.clone()).unwrap())),
    )
    .unwrap()
}

fn inspect(
    graph: &Graph,
    projection: &Projection,
    maps: &Maps,
    preferred: Option<usize>,
    totals: &mut [u64; 3],
) {
    let conn = connection(graph, projection, maps);
    let basis = CycleBasis::new(graph, preferred).unwrap();
    let degrees: Vec<_> = (0..graph.vertex_count())
        .map(|v| projection.fibre(v).unwrap().len())
        .collect();
    let expected = expected_frames(graph, maps, basis.roots(), &degrees);
    let actual = conn.tree_frames(&basis).unwrap();
    assert_eq!(
        actual
            .iter()
            .map(|p| p.images().to_vec())
            .collect::<Vec<_>>(),
        expected
    );
    let trivial = conn.reframe(&actual).unwrap();
    assert!(std::ptr::eq(trivial.graph(), graph));
    assert!(std::ptr::eq(trivial.projection(), projection));
    for &(a, b) in basis.forest() {
        assert_eq!(trivial.edge(a, b).unwrap().images(), identity(degrees[a]));
        assert_eq!(trivial.edge(b, a).unwrap().images(), identity(degrees[a]));
    }
    // Different frames at adjacent vertices, including noncommuting frames.
    let frames: Vec<_> = degrees
        .iter()
        .enumerate()
        .map(|(v, &d)| {
            let mut p = identity(d);
            if d > 1 {
                p.rotate_left(v % d);
            }
            if d > 2 && v % 2 == 1 {
                p.swap(0, 1);
            }
            Permutation::new(p).unwrap()
        })
        .collect();
    let reframed = conn.reframe(&frames).unwrap();
    for (a, b) in graph.arcs() {
        let expected = compose(
            frames[b].images(),
            &compose(&maps[&(a, b)], &inverse(frames[a].images())),
        );
        assert_eq!(reframed.edge(a, b).unwrap().images(), expected);
    }
    for &root in basis.roots() {
        let expected = expected_group(graph, maps, root, degrees[root]);
        let actual = conn.holonomy(&basis, root, expected.len()).unwrap();
        let members: BTreeSet<_> = actual
            .elements()
            .iter()
            .map(|p| p.images().to_vec())
            .collect();
        assert_eq!(actual.degree(), degrees[root]);
        assert_eq!(members, expected);
        assert!(conn.holonomy(&basis, root, expected.len() - 1).is_err());
        let transformed = reframed.holonomy(&basis, root, expected.len()).unwrap();
        let conjugates: BTreeSet<_> = expected
            .iter()
            .map(|p| {
                compose(
                    frames[root].images(),
                    &compose(p, &inverse(frames[root].images())),
                )
            })
            .collect();
        assert_eq!(
            transformed
                .elements()
                .iter()
                .map(|p| p.images().to_vec())
                .collect::<BTreeSet<_>>(),
            conjugates
        );
        assert_eq!(
            conn.loop_map(root, &[]).unwrap().images(),
            identity(degrees[root])
        );
        totals[1] += 1;
    }
    for vertex in 0..graph.vertex_count() {
        if !basis.roots().contains(&vertex) {
            assert!(conn.holonomy(&basis, vertex, 6).is_err());
        }
    }
    assert!(conn.holonomy(&basis, graph.vertex_count(), 6).is_err());
    for index in 0..basis.chords().len() {
        let walk = basis.walk(index).unwrap();
        let root = walk[0];
        let expected = trace(root, &walk[1..], degrees[root], maps);
        assert_eq!(conn.loop_map(root, &walk[1..]).unwrap().images(), expected);
        let conjugated = compose(
            frames[root].images(),
            &compose(&expected, &inverse(frames[root].images())),
        );
        assert_eq!(
            reframed.loop_map(root, &walk[1..]).unwrap().images(),
            conjugated
        );
        totals[2] += 1;
    }
    let clone = graph.clone();
    let foreign = CycleBasis::new(&clone, None).unwrap();
    assert!(conn.tree_frames(&foreign).is_err());
    if let Some(&root) = basis.roots().first() {
        assert!(conn.holonomy(&foreign, root, 6).is_err());
    }
    assert!(conn.loop_map(graph.vertex_count(), &[]).is_err());
    let mut wrong_count = frames.clone();
    wrong_count.push(Permutation::identity(0));
    assert!(conn.reframe(&wrong_count).is_err());
    if !frames.is_empty() {
        assert!(conn.reframe(&frames[1..]).is_err());
        let mut wrong_degree = frames.clone();
        wrong_degree[0] = Permutation::identity(degrees[0] + 1);
        assert!(conn.reframe(&wrong_degree).is_err());
        assert!(conn.loop_map(0, &[0]).is_err());
    }
    for (a, b) in graph.arcs() {
        assert!(conn.loop_map(a, &[b]).is_err());
    }
    totals[0] += 1;
}

fn labelled_maps(edges: &[(usize, usize)], labels: &[Vec<usize>], mut word: usize) -> Maps {
    let mut result = Maps::new();
    for &(a, b) in edges {
        let p = labels[word % labels.len()].clone();
        word /= labels.len();
        result.insert((b, a), inverse(&p));
        result.insert((a, b), p);
    }
    result
}

fn explicit_witness(totals: &mut [u64; 3]) {
    let graph = Graph::new(5, &[(0, 1), (0, 2), (1, 2), (0, 3), (0, 4), (3, 4)]).unwrap();
    let projection = Projection::new(5, (0..5).flat_map(|v| [v; 3]).collect()).unwrap();
    let mut maps = labelled_maps(&graph.edges().collect::<Vec<_>>(), &[identity(3)], 0);
    maps.insert((1, 2), vec![1, 0, 2]);
    maps.insert((2, 1), vec![1, 0, 2]);
    maps.insert((3, 4), vec![0, 2, 1]);
    maps.insert((4, 3), vec![0, 2, 1]);
    let conn = connection(&graph, &projection, &maps);
    let basis = CycleBasis::new(&graph, None).unwrap();
    let a_then_b = [1, 2, 0, 3, 4, 0];
    let b_then_a = [3, 4, 0, 1, 2, 0];
    assert_eq!(conn.loop_map(0, &a_then_b).unwrap().images(), [2, 0, 1]);
    assert_eq!(conn.loop_map(0, &b_then_a).unwrap().images(), [1, 2, 0]);
    let commutator = [1, 2, 0, 3, 4, 0, 2, 1, 0, 4, 3, 0];
    assert_eq!(
        basis.counts(0, &commutator).unwrap(),
        vec![0; graph.edge_count()]
    );
    assert_eq!(conn.loop_map(0, &commutator).unwrap().images(), [1, 2, 0]);
    for root in 0..5 {
        inspect(&graph, &projection, &maps, Some(root), totals);
    }
    // Every based closed walk through length six has a direct pointwise oracle.
    fn walks(
        conn: &Connection<'_>,
        graph: &Graph,
        maps: &Maps,
        path: &mut Vec<usize>,
        depth: usize,
    ) {
        let vertex = *path.last().unwrap();
        if vertex == path[0] {
            assert_eq!(
                conn.loop_map(path[0], &path[1..]).unwrap().images(),
                trace(path[0], &path[1..], 3, maps)
            );
        }
        if depth == 0 {
            return;
        }
        for &next in graph.neighbors(vertex).unwrap() {
            path.push(next);
            walks(conn, graph, maps, path, depth - 1);
            path.pop();
        }
    }
    for root in 0..5 {
        walks(&conn, &graph, &maps, &mut vec![root], 6);
    }
}

fn main() {
    let mut totals = [0; 3];
    let labels = [vec![0, 1, 2], vec![1, 0, 2], vec![0, 2, 1]];
    for n in 0..=4 {
        let possible: Vec<_> = (0..n)
            .flat_map(|a| ((a + 1)..n).map(move |b| (a, b)))
            .collect();
        let projection = Projection::new(n, (0..n).flat_map(|v| [v; 3]).collect()).unwrap();
        for mask in 0..(1usize << possible.len()) {
            let edges: Vec<_> = possible
                .iter()
                .enumerate()
                .filter_map(|(i, &e)| ((mask >> i) & 1 == 1).then_some(e))
                .collect();
            let graph = Graph::new(n, &edges).unwrap();
            for word in 0..labels.len().pow(edges.len() as u32) {
                let maps = labelled_maps(&edges, &labels, word);
                inspect(&graph, &projection, &maps, None, &mut totals);
                for root in 0..n {
                    inspect(&graph, &projection, &maps, Some(root), &mut totals);
                }
            }
        }
    }
    explicit_witness(&mut totals);
    // Disconnected components with empty, singleton, 2-sheet, 4-sheet and isolate fibres.
    let graph = Graph::new(8, &[(0, 1), (2, 3), (4, 5)]).unwrap();
    let degrees = [0, 0, 1, 1, 2, 2, 4, 0];
    let projection = Projection::new(
        8,
        degrees
            .iter()
            .enumerate()
            .flat_map(|(v, &d)| vec![v; d])
            .collect(),
    )
    .unwrap();
    let mut maps = Maps::new();
    for (a, b) in graph.arcs() {
        maps.insert((a, b), identity(degrees[a]));
    }
    for root in 0..8 {
        inspect(&graph, &projection, &maps, Some(root), &mut totals);
    }
    println!(
        "PASS independent holonomy: {} labelled graph/root cases; {} based component groups; {} fundamental loop pointwise checks",
        totals[0], totals[1], totals[2]
    );
}
