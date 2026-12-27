//! Independent public-client checks for Project03 Arc04.
//! The oracle applies literal edge arrays point by point; it never calls
//! Permutation::compose, inverse, apply or Connection to derive expectations.
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
};
use std::collections::BTreeMap;

type Labels = BTreeMap<(usize, usize), Vec<usize>>;

fn reversed(map: &[usize]) -> Vec<usize> {
    let mut result = vec![0; map.len()];
    for (from, &to) in map.iter().enumerate() {
        result[to] = from;
    }
    result
}

fn maps(labels: &Labels) -> Vec<(usize, usize, Permutation)> {
    labels
        .iter()
        .rev()
        .map(|(&(a, b), values)| (a, b, Permutation::new(values.clone()).unwrap()))
        .collect()
}

fn fixture() -> (Graph, Projection, Labels) {
    let edges = [(0, 1), (1, 2), (0, 2), (2, 3), (0, 3), (4, 5), (6, 7)];
    let graph = Graph::new(9, &edges).unwrap();
    let projection =
        Projection::new(9, vec![2, 0, 5, 1, 3, 4, 0, 2, 1, 5, 3, 0, 4, 2, 1, 3, 8]).unwrap();
    let forward = [
        ((0, 1), vec![1, 0, 2]),
        ((1, 2), vec![0, 2, 1]),
        ((0, 2), vec![1, 2, 0]),
        ((2, 3), vec![2, 1, 0]),
        ((0, 3), vec![0, 1, 2]),
        ((4, 5), vec![1, 0]),
        ((6, 7), vec![]),
    ];
    let mut labels = Labels::new();
    for ((a, b), p) in forward {
        labels.insert((b, a), reversed(&p));
        labels.insert((a, b), p);
    }
    (graph, projection, labels)
}

fn oracle(start: usize, path: &[usize], n: usize, labels: &Labels) -> Vec<usize> {
    (0..n)
        .map(|mut point| {
            let mut base = start;
            for &next in path {
                point = labels[&(base, next)][point];
                base = next;
            }
            point
        })
        .collect()
}

fn paths(start: usize, labels: &Labels, limit: usize) -> Vec<Vec<usize>> {
    let mut all = vec![Vec::new()];
    let mut frontier = vec![Vec::new()];
    for _ in 0..limit {
        let mut next = Vec::new();
        for path in frontier {
            let end = path.last().copied().unwrap_or(start);
            for &(a, b) in labels.keys() {
                if a == end {
                    let mut extended = path.clone();
                    extended.push(b);
                    next.push(extended);
                }
            }
        }
        all.extend(next.iter().cloned());
        frontier = next;
    }
    all
}

fn main() {
    let (graph, projection, labels) = fixture();
    let connection = Connection::new(&graph, &projection, maps(&labels)).unwrap();
    assert!(std::ptr::eq(connection.graph(), &graph));
    assert!(std::ptr::eq(connection.projection(), &projection));
    for (&(a, b), values) in &labels {
        assert_eq!(connection.edge(a, b).unwrap().images(), values);
        assert!(std::ptr::eq(
            connection.edge(a, b).unwrap(),
            connection.edge(a, b).unwrap()
        ));
    }

    // Literal traps: the two transpositions disagree under swapped order.
    assert_eq!(connection.walk(0, &[1, 2]).unwrap().images(), [2, 0, 1]);
    assert_ne!(connection.walk(0, &[1, 2]).unwrap().images(), [1, 2, 0]);
    // Relative map must live on the target, not the source, and have this order.
    assert_eq!(
        connection.compare(0, &[1, 2], &[2]).unwrap().images(),
        [1, 2, 0]
    );
    assert_eq!(
        connection.compare(0, &[3, 2], &[2]).unwrap().images(),
        [0, 2, 1]
    );
    assert_ne!(
        connection.compare(0, &[3, 2], &[2]).unwrap().images(),
        [1, 0, 2]
    );

    let mut walk_count = 0;
    let mut lift_count = 0;
    let mut join_count = 0;
    let mut comparison_count = 0;
    for start in 0..9 {
        let n = projection.fibre(start).unwrap().len();
        let all = paths(start, &labels, 6);
        for path in &all {
            let expected = oracle(start, path, n, &labels);
            assert_eq!(connection.walk(start, path).unwrap().images(), expected);
            walk_count += 1;
            let endpoint = path.last().copied().unwrap_or(start);
            let mut reverse_path: Vec<_> = path.iter().rev().skip(1).copied().collect();
            if !path.is_empty() {
                reverse_path.push(start);
            }
            assert_eq!(
                connection.walk(endpoint, &reverse_path).unwrap().images(),
                reversed(&expected)
            );
            for split in 0..=path.len() {
                let middle = if split == 0 { start } else { path[split - 1] };
                assert_eq!(
                    connection
                        .join(start, &path[..split], middle, &path[split..])
                        .unwrap()
                        .images(),
                    expected
                );
                join_count += 1;
            }
            for (rank, &global_start) in projection.fibre(start).unwrap().iter().enumerate() {
                let mut states = vec![global_start];
                let mut current = start;
                let mut point = rank;
                for &dest in path {
                    point = labels[&(current, dest)][point];
                    states.push(projection.fibre(dest).unwrap()[point]);
                    current = dest;
                }
                let actual = connection.lift(global_start, path).unwrap();
                assert_eq!(actual, states);
                assert_eq!(actual.len(), path.len() + 1);
                for (&state, &base) in actual
                    .iter()
                    .zip(std::iter::once(&start).chain(path.iter()))
                {
                    assert_eq!(projection.project(state).unwrap(), base);
                }
                lift_count += 1;
            }
        }
        // All based route pairs through length four, grouped by actual target.
        let short: Vec<_> = all.iter().filter(|p| p.len() <= 4).collect();
        for first in &short {
            let target = first.last().copied().unwrap_or(start);
            let a = oracle(start, first, n, &labels);
            for second in &short {
                if second.last().copied().unwrap_or(start) != target {
                    continue;
                }
                let b = oracle(start, second, n, &labels);
                let mut expected = vec![0; n];
                for source in 0..n {
                    expected[b[source]] = a[source];
                }
                assert_eq!(
                    connection.compare(start, first, second).unwrap().images(),
                    expected
                );
                comparison_count += 1;
            }
        }
    }

    // Construct the competing fixed-index rule over exactly the same inputs.
    let identity_labels: Labels = labels
        .iter()
        .map(|(&edge, p)| (edge, (0..p.len()).collect()))
        .collect();
    let flat = Connection::new(&graph, &projection, maps(&identity_labels)).unwrap();
    assert_eq!(flat.compare(0, &[1, 2], &[2]).unwrap().images(), [0, 1, 2]);
    assert_ne!(
        flat.compare(0, &[1, 2], &[2]).unwrap(),
        connection.compare(0, &[1, 2], &[2]).unwrap()
    );

    // All caller errors are checked by the public API, including late failures.
    for bad in [9, usize::MAX] {
        assert!(connection.edge(bad, 0).is_err());
        assert!(connection.edge(0, bad).is_err());
        assert!(connection.walk(bad, &[]).is_err());
        assert!(connection.walk(0, &[1, 2, bad]).is_err());
        assert!(connection.join(0, &[], bad, &[]).is_err());
        assert!(connection.compare(0, &[], &[bad]).is_err());
    }
    for bad in [projection.state_count(), usize::MAX] {
        assert!(connection.lift(bad, &[]).is_err());
    }
    for &(a, b) in &[(0, 0), (0, 4), (4, 6), (8, 8)] {
        assert!(connection.edge(a, b).is_err());
        assert!(connection.walk(a, &[b]).is_err());
    }
    assert!(connection.lift(1, &[1, 2, 4]).is_err());
    assert!(connection.join(0, &[1], 2, &[3]).is_err());
    assert!(connection.join(0, &[], 1, &[]).is_err());
    assert!(connection.join(0, &[1], 1, &[4]).is_err());
    assert!(connection.compare(0, &[1], &[2]).is_err());
    assert!(connection.compare(0, &[1, 2], &[1, 2, 4]).is_err());
    assert_eq!(connection.walk(8, &[]).unwrap().images(), [0]);
    assert_eq!(connection.lift(16, &[]).unwrap(), [16]);
    assert_eq!(connection.walk(6, &[7, 6, 7]).unwrap().images(), []);
    assert_eq!(
        connection.compare(6, &[7], &[7, 6, 7]).unwrap().images(),
        []
    );
    assert_eq!(connection.join(6, &[7], 7, &[6]).unwrap().images(), []);

    // Constructor rejection, with no dependence on private error variant names.
    assert!(Permutation::new(vec![0, 0, 2]).is_err());
    assert!(Permutation::new(vec![0, 1, 3]).is_err());
    let entries = maps(&labels);
    for omit in 0..entries.len() {
        let mut incomplete = entries.clone();
        incomplete.remove(omit);
        assert!(Connection::new(&graph, &projection, incomplete).is_err());
    }
    let mut duplicate = entries.clone();
    duplicate.push(entries[0].clone());
    assert!(Connection::new(&graph, &projection, duplicate).is_err());
    for (a, b) in [(0, 0), (0, 4), (9, 0), (0, usize::MAX)] {
        let mut extra = entries.clone();
        extra.push((a, b, Permutation::new(vec![0, 1, 2]).unwrap()));
        assert!(Connection::new(&graph, &projection, extra).is_err());
    }
    for replacement in [vec![], vec![0, 1], vec![0, 1, 2, 3], vec![0, 1, 2]] {
        let mut wrong = entries.clone();
        let item = wrong
            .iter_mut()
            .find(|(a, b, _)| *a == 0 && *b == 1)
            .unwrap();
        item.2 = Permutation::new(replacement).unwrap();
        assert!(Connection::new(&graph, &projection, wrong).is_err());
    }
    let wrong_base = Projection::new(10, vec![]).unwrap();
    assert!(Connection::new(&graph, &wrong_base, Vec::new()).is_err());
    let edge = Graph::new(2, &[(0, 1)]).unwrap();
    let uneven = Projection::new(2, vec![0, 1, 0]).unwrap();
    assert!(
        Connection::new(
            &edge,
            &uneven,
            [
                (0, 1, Permutation::new(vec![0, 1]).unwrap()),
                (1, 0, Permutation::new(vec![0]).unwrap())
            ]
        )
        .is_err()
    );
    let half_empty = Projection::new(2, vec![0]).unwrap();
    assert!(
        Connection::new(
            &edge,
            &half_empty,
            [
                (0, 1, Permutation::new(vec![0]).unwrap()),
                (1, 0, Permutation::new(vec![]).unwrap())
            ]
        )
        .is_err()
    );
    let empty_graph = Graph::new(0, &[]).unwrap();
    let empty_projection = Projection::new(0, vec![]).unwrap();
    let empty = Connection::new(&empty_graph, &empty_projection, Vec::new()).unwrap();
    assert!(empty.walk(0, &[]).is_err());
    assert!(empty.lift(0, &[]).is_err());

    // Sparse occupied fibres and distant isolates cannot be indexed as states.
    let sparse_graph = Graph::new(1024, &[(511, 1023)]).unwrap();
    let sparse_projection = Projection::new(1024, vec![1023, 511, 1023, 511]).unwrap();
    let swap = Permutation::new(vec![1, 0]).unwrap();
    let sparse = Connection::new(
        &sparse_graph,
        &sparse_projection,
        [(511, 1023, swap.clone()), (1023, 511, swap)],
    )
    .unwrap();
    assert_eq!(sparse.lift(1, &[1023, 511]).unwrap(), [1, 2, 1]);
    assert_eq!(sparse.walk(0, &[]).unwrap().images(), []);
    println!(
        "independent oracle: {walk_count} walks, {join_count} joins, {lift_count} lifts, {comparison_count} target comparisons; invalid/empty/sparse/disconnected boundaries passed"
    );
}
