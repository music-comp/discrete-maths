//! Verify the public transport API from the packaged crate with mt-rs 0.8.0.
//! The chord sequence is taken from the preserved Four Returns walk.
//! Keep all four physical voices until a projection is explicitly requested.
use music_comp_discrete_maths::{
    fibre::Projection,
    finite::CyclicSet,
    graph::Graph,
    group::Permutation,
    transport::Connection,
    traversal::{PeriodicScale, uniform_shift},
};
use music_comp_mt::{
    oth::OthSymbol,
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::*,
};
type V = VoicedChord;
fn same(x: V, y: V) -> bool {
    uniform_shift(&x.pitches().map(i64::from), &y.pitches().map(i64::from))
        .is_some_and(|n| n % 12 == 0)
}
// Exhaust all eight unit motions, independently of the chord adjacency test.
fn carry(x: V, target: PcChord) -> V {
    let mut matches = vec![];
    for i in 0..4 {
        for d in [-1i8, 1] {
            let mut p = x.pitches();
            p[i] = p[i].checked_add_signed(d).unwrap();
            if let Ok(y) = V::new(p) {
                if y.to_pc_chord().ok() == Some(target) {
                    matches.push(y);
                }
            }
        }
    }
    assert_eq!(matches.len(), 1);
    matches[0]
}
fn successor(x: V) -> V {
    let notes = x.pitches().map(i64::from);
    let keys = CyclicSet::new(12, x.to_pc_chord().unwrap().pcs().map(u32::from)).unwrap();
    let scale = PeriodicScale::new(&keys, notes[0]).unwrap();
    let result =
        V::new(notes.map(|n| u8::try_from(scale.shift(n, 1).unwrap().coordinate).unwrap()))
            .unwrap();
    assert_eq!(result, t1(&x).unwrap());
    result
}
fn rank(row: &[V; 8], x: V) -> usize {
    let hits: Vec<_> = row
        .iter()
        .enumerate()
        .filter(|(_, v)| same(x, **v))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(hits.len(), 1);
    hits[0]
}
fn main() {
    let space = BaseSpace::new();
    let chords = space.chords();
    let n = space.len();
    let graph = Graph::from_predicate(n, |i, j| is_adjacent(&chords[i], &chords[j]));
    assert_eq!((n, graph.edge_count()), (228, 600));
    assert!(graph.is_connected());
    assert!(graph.arcs().eq(space.arcs()));
    // Local ranks 0..4 and 4..8 count successor rather than predecessor steps.
    let states: Vec<[V; 8]> = chords
        .iter()
        .map(|chord| {
            let fifths = inversion_cycle(&quintal_root(chord, 3).unwrap()).unwrap();
            let fourths = quartal_inversion_cycle(&quartal_root(chord, 3).unwrap()).unwrap();
            std::array::from_fn(|i| {
                if i < 4 {
                    fifths[i]
                } else {
                    fourths[(8 - i) % 4].into_voiced()
                }
            })
        })
        .collect();
    let p = Projection::new(n, (0..n).cycle().take(n * 8).collect()).unwrap();
    let mut maps = vec![];
    let mut checks = 0;
    for (i, j) in graph.arcs() {
        let mut images = vec![];
        for (k, x) in states[i].iter().copied().enumerate() {
            let y = carry(x, chords[j]);
            assert_eq!(y.to_pc_chord().unwrap(), chords[j]);
            let h = rank(&states[j], y);
            assert_eq!(h / 4, k / 4);
            assert_eq!(
                OthSymbol::try_from(x).unwrap().stack().kind(),
                OthSymbol::try_from(y).unwrap().stack().kind()
            );
            assert_eq!(l1_distance(&x, &y), 1);
            assert_eq!(carry(y, chords[i]), x);
            assert_eq!(carry(successor(x), chords[j]), successor(y));
            images.push(h);
            checks += 1;
        }
        maps.push((i, j, Permutation::new(images).unwrap()));
    }
    assert_eq!(checks, 9600);
    let common = Connection::new(&graph, &p, maps).unwrap();
    let fixed = Connection::new(
        &graph,
        &p,
        graph.arcs().map(|(i, j)| (i, j, Permutation::identity(8))),
    )
    .unwrap();
    // Check actual global lifts on each edge, not just the data used to build them.
    for (i, j) in graph.arcs() {
        for k in 0..8 {
            let initial = i + n * k;
            let actual = common.lift(initial, &[j, i]).unwrap();
            let h = rank(&states[j], carry(states[i][k], chords[j]));
            assert_eq!(actual, [initial, j + n * h, initial]);
            assert_eq!(
                fixed.lift(initial, &[j, i]).unwrap(),
                [initial, j + n * k, initial]
            );
        }
    }
    // Parse the original physical score, not a synthetic loop of labels.
    let score: Vec<_> = include_str!("walk.txt")
        .lines()
        .filter_map(|line| {
            let raw = line.split_once('[')?.1.split_once(']')?.0;
            Some(
                V::new(
                    raw.split(',')
                        .map(|s| s.trim().parse::<u8>().unwrap())
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap(),
                )
                .unwrap(),
            )
        })
        .collect();
    assert_eq!(score.len(), 49);
    let vertices: Vec<_> = score
        .iter()
        .map(|v| space.chord_index(&v.to_pc_chord().unwrap()).unwrap())
        .collect();
    let home = vertices[0];
    let away = vertices[6];
    let first = &vertices[1..=6];
    let second: Vec<_> = vertices[6..=11].iter().rev().copied().collect();
    assert_eq!(vertices[12], home);
    assert_eq!(states[home][0], score[0]);
    let shift = Permutation::new(vec![1, 2, 3, 0, 5, 6, 7, 4]).unwrap();
    let id = Permutation::identity(8);
    let compare = common.compare(home, first, &second).unwrap();
    assert_eq!(compare, shift);
    assert_eq!(
        common.compare(home, &second, first).unwrap(),
        shift.inverse()
    );
    assert_eq!(common.walk(home, &[]).unwrap(), id);
    assert_eq!(
        common.join(home, first, away, &vertices[7..=12]).unwrap(),
        shift
    );
    assert!(common.join(home, first, home, &second).is_err());
    assert!(common.compare(home, first, &[]).is_err());
    assert_eq!(fixed.compare(home, first, &second).unwrap(), id);
    assert_eq!(fixed.walk(home, &vertices[1..=12]).unwrap(), id);
    for k in 0..8 {
        let mut arrivals = vec![];
        for route in [first, second.as_slice()] {
            let start = home + k * n;
            let lift = common.lift(start, route).unwrap();
            let indexed = fixed.lift(start, route).unwrap();
            let mut x = states[home][k];
            let mut performed = vec![x];
            let mut static_rank = vec![x];
            for (step, &j) in route.iter().enumerate() {
                x = carry(x, chords[j]);
                performed.push(x);
                static_rank.push(states[j][k]);
                assert_eq!(lift[step + 1], j + n * rank(&states[j], x));
                assert_eq!(indexed[step + 1], j + n * k);
            }
            assert_eq!(
                common.walk(home, route).unwrap().apply(k),
                Some(rank(&states[away], x))
            );
            assert_eq!(lift.len(), 7);
            assert_eq!(indexed.len(), 7);
            arrivals.push(x);
            if k == 0 {
                for phrase in [performed, static_rank] {
                    println!(
                        "phrase {:?}",
                        phrase.iter().map(|x| x.pitches()).collect::<Vec<_>>()
                    );
                }
            }
        }
        assert_eq!(successor(arrivals[1]), arrivals[0]);
        assert_eq!(
            compare.apply(rank(&states[away], arrivals[1])),
            Some(rank(&states[away], arrivals[0]))
        );
        if k == 0 {
            assert_eq!(arrivals[0].pitches(), [48, 56, 65, 71]);
            assert_eq!(arrivals[1].pitches(), [47, 53, 60, 68]);
        }
    }
    let all = common.lift(home, &vertices[1..]).unwrap();
    assert_eq!(all.len(), 49);
    let mut x = score[0];
    for (i, &j) in vertices.iter().enumerate() {
        if i > 0 {
            x = carry(x, chords[j]);
        }
        assert_eq!(score[i], x);
        assert_eq!(all[i], j + n * rank(&states[j], x));
    }
    assert_eq!(all[48], home);
    assert_eq!(x.pitches(), score[0].pitches().map(|v| v + 12));
    println!(
        "{n} sets, 600 edges, {checks} directed lifts per rule, 8 starts on both routes, comparison {:?} versus identity, 49 registered score rows, +12 semitones",
        compare.images()
    );
}
