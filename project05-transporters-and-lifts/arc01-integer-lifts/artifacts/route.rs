//! Independent route-only oracle: derive each move from the two pitch-class
//! set differences, rather than enumerate voice/sign candidates as main.rs does.
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{Connection, IntegerConnection, IntegerMap},
};
use std::{collections::BTreeMap, env, fs};
type Quartet = [i64; 4];
fn pcs(notes: Quartet) -> Quartet {
    let mut result = notes.map(|n| n.rem_euclid(12));
    result.sort();
    result
}
fn rising(notes: Quartet, collection: Quartet) -> Quartet {
    notes.map(|n| {
        let rank = collection.binary_search(&n.rem_euclid(12)).unwrap();
        let next = (rank + 1) % 4;
        n.div_euclid(12) * 12 + collection[next] + if next == 0 { 12 } else { 0 }
    })
}
fn physical_step(notes: Quartet, target: Quartet) -> Quartet {
    let source = pcs(notes);
    let removed = source
        .into_iter()
        .filter(|p| !target.contains(p))
        .collect::<Vec<_>>();
    let added = target
        .into_iter()
        .filter(|p| !source.contains(p))
        .collect::<Vec<_>>();
    assert_eq!((removed.len(), added.len()), (1, 1));
    let delta = match (added[0] - removed[0]).rem_euclid(12) {
        1 => 1,
        11 => -1,
        _ => panic!("not a semitone edge"),
    };
    let moved = notes.map(|n| {
        if n.rem_euclid(12) == removed[0] {
            n + delta
        } else {
            n
        }
    });
    assert_eq!(pcs(moved), target);
    moved
}
fn main() {
    let root = std::path::PathBuf::from(env::args_os().nth(1).unwrap());
    let score = fs::read_to_string(root.join("walk.txt"))
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| {
            l.split_once('[')
                .unwrap()
                .1
                .split_once(']')
                .unwrap()
                .0
                .split(',')
                .map(|x| x.trim().parse::<i64>().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect::<Vec<Quartet>>();
    assert_eq!(score.len(), 49);
    let catalogue = fs::read_to_string(root.join("catalogue.txt")).unwrap();
    let data = catalogue
        .lines()
        .map(|line| {
            let row = line
                .split_whitespace()
                .map(|n| n.parse::<i64>().unwrap())
                .collect::<Vec<_>>();
            let collection: Quartet = row[..4].try_into().unwrap();
            let mut representatives = Vec::new();
            for seed in [&row[4..8], &row[8..12]] {
                let mut notes: Quartet = seed.try_into().unwrap();
                for _ in 0..4 {
                    representatives.push(notes);
                    notes = rising(notes, collection);
                }
            }
            (collection, representatives)
        })
        .collect::<BTreeMap<_, _>>();
    let mut collections = score.iter().copied().map(pcs).collect::<Vec<_>>();
    collections.sort();
    collections.dedup();
    let vertex = |notes| collections.binary_search(&pcs(notes)).unwrap();
    let route = score.iter().copied().map(vertex).collect::<Vec<_>>();
    assert_eq!(route[0], route[12]);
    for lap in 0..4 {
        assert_eq!(&route[lap * 12..=lap * 12 + 12], &route[..=12]);
    }
    let n = collections.len();
    let graph = Graph::new(
        n,
        &route.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>(),
    )
    .unwrap();
    let projection = Projection::new(n, (0..8).flat_map(|_| 0..n).collect()).unwrap();
    let representative = |v: usize, rank: usize| data[&collections[v]][rank];
    let mut finite_data = Vec::new();
    let mut lift_data = Vec::new();
    for (from, to) in graph.arcs() {
        let mut images = Vec::new();
        let mut offsets = Vec::new();
        for rank in 0..8 {
            let moved = physical_step(representative(from, rank), collections[to]);
            let family = 4 * (rank / 4);
            let answers = (family..family + 4)
                .filter_map(|target| {
                    let differences = std::array::from_fn::<_, 4, _>(|voice| {
                        moved[voice] - representative(to, target)[voice]
                    });
                    (differences.iter().all(|&d| d == differences[0])
                        && differences[0].rem_euclid(12) == 0)
                        .then_some((target, differences[0] / 12))
                })
                .collect::<Vec<_>>();
            assert_eq!(answers.len(), 1);
            images.push(answers[0].0);
            offsets.push(answers[0].1);
        }
        finite_data.push((from, to, Permutation::new(images).unwrap()));
        lift_data.push((from, to, offsets));
    }
    let finite = Connection::new(&graph, &projection, finite_data).unwrap();
    let lifted = IntegerConnection::new(&finite, lift_data).unwrap();
    let start = route[0];
    let forward = &route[1..];
    let backward = route[..48].iter().rev().copied().collect::<Vec<_>>();
    let full = lifted.walk(start, forward).unwrap();
    assert_eq!(
        full,
        IntegerMap::new(Permutation::identity(8), vec![1; 8]).unwrap()
    );
    assert_eq!(
        lifted.walk(start, &backward).unwrap(),
        full.inverse().unwrap()
    );
    let lap = lifted.walk(start, &route[1..=12]).unwrap();
    assert_eq!(lap.permutation().images(), &[1, 2, 3, 0, 5, 6, 7, 4]);
    let twice = lap.compose(&lap).unwrap();
    assert_eq!(twice.compose(&twice).unwrap(), full);
    let voices =
        |(global, k): (usize, i64)| representative(global % n, global / n).map(|x| x + 12 * k);
    let mut score_rank = None;
    let mut physical_checks = 0;
    for rank in 0..8 {
        for k in [-3, 0, 2] {
            let first = (rank * n + start, k);
            let trace = lifted.trace(first, forward).unwrap();
            assert_eq!(
                trace.iter().map(|s| s.0).collect::<Vec<_>>(),
                finite.lift(first.0, forward).unwrap()
            );
            assert_eq!(trace[48], (first.0, k + 1));
            assert_eq!(
                lifted.trace(trace[48], &backward).unwrap(),
                trace.iter().rev().copied().collect::<Vec<_>>()
            );
            assert_eq!(lifted.trace(first, &[]).unwrap(), [first]);
            let mut literal = voices(first);
            if k == 0 && literal == score[0] {
                score_rank = Some(rank);
            }
            for edge in 0..48 {
                literal = physical_step(literal, collections[route[edge + 1]]);
                assert_eq!(voices(trace[edge + 1]), literal);
                if k == 0 && voices(first) == score[0] {
                    assert_eq!(literal, score[edge + 1]);
                }
                physical_checks += 1;
            }
            assert_eq!(literal, voices(first).map(|x| x + 12));
        }
    }
    assert!(score_rank.is_some());
    println!(
        "PASS route-only physical oracle: {n} vertices, {} edges, {physical_checks} movements, 8 ranks x 3 registers, 49 scored tuples at rank {}, four-lap +1, exact reversal, finite projection, one-lap four-cycles",
        graph.edge_count(),
        score_rank.unwrap()
    );
}
