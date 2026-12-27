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
                if y.to_pc_chord() == Ok(target) {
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

// GF08–09. The displacement oracle sees only pitch classes. It never reads
// edge maps, representatives, tree frames or accumulated group elements.
fn signed_step(x: PcChord, y: PcChord) -> i64 {
    let a = x.pcs().into_iter().find(|p| !y.pcs().contains(p)).unwrap();
    let b = y.pcs().into_iter().find(|p| !x.pcs().contains(p)).unwrap();
    match (b + 12 - a) % 12 {
        1 => 1,
        11 => -1,
        _ => panic!("expected a unit move"),
    }
}
fn test_returns(
    chords: &[PcChord],
    common: &Connection<'_>,
    fixed: &Connection<'_>,
    vertices: &[usize],
) {
    use music_comp_discrete_maths::graph::CycleBasis;
    use std::collections::BTreeMap;
    let graph = common.graph();
    let home = vertices[0];
    let away = vertices[6];
    let id = Permutation::identity(8);
    let rotate =
        |k: usize| Permutation::new((0..8).map(|i| 4 * (i / 4) + (i + k) % 4).collect()).unwrap();
    let origins: Vec<usize> = (0..chords.len()).map(|i| (i * 7 + i / 3) % 4).collect();
    let frames: Vec<_> = origins.iter().map(|&h| rotate(4 - h)).collect();
    let relabel = common.reframe(&frames).unwrap();
    for (x, y) in graph.arcs() {
        for k in 0..8 {
            let old = common.edge(x, y).unwrap().images()[k];
            let expected = 4 * (old / 4) + (old + 4 - origins[y]) % 4;
            assert_eq!(
                relabel.edge(x, y).unwrap().images()[4 * (k / 4) + (k + 4 - origins[x]) % 4],
                expected
            );
        }
    }
    let mut root_groups = vec![];
    let mut trees = vec![];
    for start in [home, away] {
        let basis = CycleBasis::new(graph, Some(start)).unwrap();
        assert_eq!((basis.forest().len(), basis.chords().len()), (227, 373));
        let mut tree: Vec<_> = basis
            .forest()
            .iter()
            .map(|&(p, q)| (p.min(q), p.max(q)))
            .collect();
        tree.sort_unstable();
        trees.push(tree);
        let flat_frames = common.tree_frames(&basis).unwrap();
        let flat = common.reframe(&flat_frames).unwrap();
        assert_eq!(flat_frames[start], id);
        for &(a, b) in basis.forest() {
            assert_eq!(flat.edge(a, b).unwrap(), &id);
            assert_eq!(flat.edge(b, a).unwrap(), &id);
        }
        let group = common.holonomy(&basis, start, 4).unwrap();
        assert_eq!(group.order(), 4);
        assert!(common.holonomy(&basis, start, 3).is_err());
        assert_eq!(fixed.holonomy(&basis, start, 1).unwrap().order(), 1);
        assert!(fixed.holonomy(&basis, start, 0).is_err());
        for other in [&flat, &relabel] {
            let g = other.holonomy(&basis, start, 4).unwrap();
            assert_eq!(g.order(), group.order());
            assert!(g.elements().iter().all(|p| group.contains(p)));
        }
        for k in 0..4 {
            assert!(group.contains(&rotate(k)));
        }
        let mut histogram = BTreeMap::new();
        let mut witness = None;
        for (j, &(x, y)) in basis.chords().iter().enumerate() {
            let route = basis.walk(j).unwrap();
            assert_eq!(route[0], start);
            let signed: i64 = route
                .windows(2)
                .map(|w| signed_step(chords[w[0]], chords[w[1]]))
                .sum();
            assert_eq!(signed % 12, 0);
            let turn = signed / 12;
            *histogram.entry(turn).or_insert(0usize) += 1;
            let expected = rotate(turn.rem_euclid(4) as usize);
            let back: Vec<_> = route.iter().rev().skip(1).copied().collect();
            assert_eq!(common.loop_map(start, &route[1..]).unwrap(), expected);
            assert_eq!(common.loop_map(start, &back).unwrap(), expected.inverse());
            assert_eq!(relabel.loop_map(start, &route[1..]).unwrap(), expected);
            assert_eq!(flat.loop_map(start, &route[1..]).unwrap(), expected);
            assert_eq!(flat.edge(x, y).unwrap(), &expected);
            assert_eq!(fixed.loop_map(start, &route[1..]).unwrap(), id);
            if turn % 2 != 0 && witness.is_none() {
                witness = Some((j, turn));
            }
        }
        println!(
            "root {start}: 373 returns {histogram:?}, odd generator {:?}, tree trivialised, subgroup orders 4 and 1",
            witness.unwrap()
        );
        root_groups.push(group);
    }
    assert_ne!(trees[0], trees[1]);
    let q = common.walk(home, &vertices[1..=6]).unwrap();
    for g in root_groups[0].elements() {
        let conjugate = q.compose(g).unwrap().compose(&q.inverse()).unwrap();
        assert!(root_groups[1].contains(&conjugate));
    }
    assert_eq!(common.loop_map(home, &vertices[1..=12]).unwrap(), rotate(1));
    assert_eq!(common.loop_map(home, &vertices[1..]).unwrap(), id);
    assert_eq!(fixed.loop_map(home, &vertices[1..=12]).unwrap(), id);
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
    test_returns(chords, &common, &fixed, &vertices);
    let home = vertices[0];
    search(&space, &common, &states, &score, home);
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
// Independent of the package's demonstration. Validate fully registered
// lifts against the actual mt-rs catalogue, including a common octave.
fn search(space: &BaseSpace, common: &Connection<'_>, states: &[[V; 8]], score: &[V], home: usize) {
    let n = states.len();
    let encoded: String = space
        .chords()
        .iter()
        .zip(states)
        .map(|(c, row)| {
            c.pcs()
                .into_iter()
                .chain(row[0].pitches())
                .chain(row[4].pitches())
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(" ")
                + "\n"
        })
        .collect();
    assert_eq!(encoded, include_str!("catalogue.txt"));
    type P = [u8; 4];
    let a = score[0].pitches();
    let b = successor(score[0]).pitches();
    let top = a.map(|x| x + 12);
    assert_eq!(b, [50, 57, 67, 72]);
    let bound = |end: P| {
        move |s: usize, x: &P| {
            x.iter()
                .enumerate()
                .all(|(i, v)| a[i] <= *v && *v <= end[i])
                && V::new(*x).is_ok_and(|v| same(v, states[s % n][s / n]))
        }
    };
    let ascend = |_: usize, x: &P, t: usize| {
        let target = space.chords()[t % n];
        let y = carry(V::new(*x).unwrap(), target).pitches();
        (y > *x).then_some(y)
    };
    let start = (home, a);
    let goal = (home + n, b);
    let cap = 10000;
    // Deny every intermediate pitch set in the archived first lap.
    let avoid: Vec<_> = score[1..12]
        .iter()
        .map(|v| space.chord_index(&v.to_pc_chord().unwrap()).unwrap())
        .collect();
    assert_eq!(
        avoid
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        11
    );
    let other = common
        .shortest_lift_by(
            start,
            goal,
            cap,
            |s, x| bound(b)(s, x) && !avoid.contains(&(s % n)),
            ascend,
        )
        .unwrap()
        .unwrap();
    assert_eq!((other.len(), other[0], other[12]), (13, start, goal));
    let off: Vec<_> = other.iter().map(|x| x.0 % n).collect();
    assert!(off[1..12].iter().all(|v| !avoid.contains(v)));
    let mut original = vec![home];
    original.extend_from_slice(&avoid);
    original.push(home);
    let reverse_a: Vec<_> = original.iter().copied().rev().collect();
    let reverse_b: Vec<_> = off.iter().copied().rev().collect();
    let mut v = score[0];
    let mut current = home;
    println!("Stair 0 48 55 62 69");
    for (j, route) in [&original, &off, &reverse_a, &reverse_b]
        .into_iter()
        .enumerate()
    {
        let ids = common.lift(current, &route[1..]).unwrap();
        for (i, &vertex) in route.iter().enumerate().skip(1) {
            let old = v;
            v = carry(v, space.chords()[vertex]);
            current = ids[i];
            assert_eq!(current, vertex + n * rank(&states[vertex], v));
            assert_eq!(l1_distance(&v, &old), 1);
            assert_eq!(v.pitches() > old.pitches(), j < 2);
            if j == 0 {
                assert_eq!(v, score[i]);
            }
            let [w, x, y, z] = v.pitches();
            println!("Stair {} {w} {x} {y} {z}", j * 12 + i);
        }
        assert_eq!(v, score[[12, 24, 12, 0][j]]);
    }
    assert_eq!(v, score[0]);

    assert_eq!(common.graph().distance(home, home).unwrap(), Some(0));
    assert_eq!(
        common.shortest_lift(home, home, 1).unwrap().unwrap(),
        [home]
    );
    assert!(
        common
            .shortest_lift(home, home + 4 * n, cap)
            .unwrap()
            .is_none()
    );
    let unrestricted = common.shortest_lift(home, home + n, cap).unwrap().unwrap();
    assert_eq!(unrestricted.len(), 13);
    assert!(
        common
            .shortest_lift_by(start, goal, 1, bound(b), ascend)
            .is_err()
    );
    assert!(
        common
            .shortest_lift_by(start, goal, cap, bound(a), ascend)
            .is_err()
    );
    assert!(
        common
            .shortest_lift_by(start, (home, b), cap, bound(b), ascend)
            .is_err()
    );
    assert!(
        common
            .shortest_lift_by(start, goal, cap, bound(b), |_, _, _| None)
            .unwrap()
            .is_none()
    );
    for (target, expected) in [(goal, 12), ((home, top), 48)] {
        let route = common
            .shortest_lift_by(start, target, cap, bound(target.1), ascend)
            .unwrap()
            .unwrap();
        let lower: usize = a
            .iter()
            .zip(target.1)
            .map(|(x, y)| x.abs_diff(y) as usize)
            .sum();
        assert_eq!((lower, route.len()), (expected, expected + 1));
        assert_eq!(route[0], start);
        assert_eq!(*route.last().unwrap(), target);
        let mut word = String::new();
        for pair in route.windows(2) {
            let [(s, x), (t, y)] = [pair[0], pair[1]];
            assert_eq!(common.lift(s, &[t % n]).unwrap(), [s, t]);
            let diff: Vec<_> = (0..4).filter(|&i| x[i] != y[i]).collect();
            assert_eq!(diff.len(), 1);
            assert_eq!(x[diff[0]] + 1, y[diff[0]]);
            assert_eq!(
                carry(V::new(x).unwrap(), space.chords()[t % n]).pitches(),
                y
            );
            word.push(char::from(b'1' + diff[0] as u8));
        }
        println!(
            "GF10 {expected} moves, word {word}, recorded path match {}",
            route.iter().zip(score).all(|((_, x), v)| *x == v.pitches())
        );
    }
}
