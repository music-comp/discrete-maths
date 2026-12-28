//! Arc03 extends Arc01’s registered playback client with the actual score,
//! semitone laws, coordinate changes, cycles, complete witnesses and search.
//! Seed expansion and physical movement adapted from planning/artifacts/check-musical-transport.rs.
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::{FiniteAction, Permutation},
    transport::{Connection, IntegerConnection},
};
use std::{collections::BTreeMap, env, fs};
mod performance;
type V = [i32; 4];

fn pc(v: V) -> V {
    let mut r = v.map(|n| n.rem_euclid(12));
    r.sort();
    r
}

fn step(v: V) -> V {
    v.map(|x| {
        (x + 1..=x + 12)
            .find(|y| pc(v).contains(&y.rem_euclid(12)))
            .unwrap()
    })
}

fn advance(v: V, target: V) -> Option<V> {
    let mut q = Vec::new();
    for i in 0..4 {
        for d in [-1, 1] {
            let mut t = v;
            t[i] += d;
            if pc(t) == target {
                q.push(t)
            }
        }
    }
    assert!(q.len() < 2);
    q.pop()
}

fn main() {
    let dir = std::path::PathBuf::from(env::args_os().nth(1).unwrap());
    let mut cat = BTreeMap::<V, Vec<V>>::new();
    for line in fs::read_to_string(dir.join("catalogue.txt"))
        .unwrap()
        .lines()
    {
        let row: Vec<i32> = line
            .split_whitespace()
            .map(|p| p.parse().unwrap())
            .collect();
        let c: V = row[..4].try_into().unwrap();
        let mut states = vec![];
        for i in [4, 8] {
            let mut v: V = row[i..i + 4].try_into().unwrap();
            for _ in 0..4 {
                assert_eq!(pc(v), c);
                states.push(v);
                v = step(v);
            }
        }
        assert!(cat.insert(c, states).is_none());
    }
    let score: Vec<V> = fs::read_to_string(dir.join("walk.txt"))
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
                .split(", ")
                .map(|v| v.parse().unwrap())
                .collect::<Vec<i32>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!((cat.len(), score.len()), (228, 49));

    let keys: Vec<_> = cat.keys().copied().collect();
    let n = keys.len();
    let seed = |i: usize, r: usize| cat[&keys[i]][r];
    let graph = Graph::from_predicate(n, |x, y| advance(seed(x, 0), keys[y]).is_some());
    let proj = Projection::new(n, (0..8).flat_map(|_| 0..n).collect()).unwrap();
    let mut edges = vec![];
    let mut carries = vec![];
    let mut varying = 0;
    for (x, y) in graph.arcs() {
        let mut images = vec![];
        let mut shifts = vec![];
        for rank in 0..8 {
            let moved = advance(seed(x, rank), keys[y]).unwrap();
            let family = 4 * (rank / 4);
            let matches: Vec<_> = (family..family + 4)
                .filter_map(|j| {
                    let dest = seed(y, j);
                    let d = moved[0] - dest[0];
                    (d % 12 == 0 && dest.map(|a| a + d) == moved).then_some((j, i64::from(d / 12)))
                })
                .collect();
            assert_eq!(matches.len(), 1);
            images.push(matches[0].0);
            shifts.push(matches[0].1);
        }
        varying += usize::from(shifts.iter().any(|&d| d != shifts[0]));
        edges.push((x, y, Permutation::new(images).unwrap()));
        carries.push((x, y, shifts));
    }
    assert_eq!((edges.len(), varying), (1200, 290));
    let finite = Connection::new(&graph, &proj, edges).unwrap();
    let lift = IntegerConnection::new(&finite, carries).unwrap();
    let voices =
        |(id, k): (usize, i64)| seed(id % n, id / n).map(|v| v + 12 * i32::try_from(k).unwrap());
    let mut checked = 0;
    for (x, y) in graph.arcs() {
        for i in 0..8 {
            let start = (i * n + x, 0);
            let end = lift.step(start, y).unwrap();
            assert_eq!(voices(end), advance(voices(start), keys[y]).unwrap());
            assert_eq!(end.0, finite.lift(start.0, &[y]).unwrap()[1]);
            assert_eq!(lift.step(end, x).unwrap(), start);
            checked += 1;
        }
    }
    println!("{checked} directed voicings, {varying} edges with rank-dependent offsets");
    assert_eq!(checked, 9600);
    let index = |v| keys.binary_search(&pc(v)).unwrap();
    let x = index(score[0]);
    let path = score[1..=12]
        .iter()
        .copied()
        .map(index)
        .collect::<Vec<_>>()
        .repeat(4);
    let back: Vec<_> = path[..47].iter().copied().rev().chain([x]).collect();
    let up = lift.walk(x, &path).unwrap();
    let down = lift.walk(x, &back).unwrap();
    let idle = lift.walk(x, &[]).unwrap();
    assert_eq!(up.permutation(), idle.permutation());
    assert_eq!(up.offsets(), &[1; 8]);
    assert_eq!(idle.offsets(), &[0; 8]);
    assert_eq!(down.offsets(), &[-1; 8]);
    assert_eq!(up.inverse().unwrap(), down);
    assert_eq!(up.compose(&down).unwrap(), idle);
    let mut score_matches = 0;
    for i in 0..8 {
        let start = (i * n + x, 0);
        let trace = lift.trace(start, &path).unwrap();
        assert_eq!(
            trace.iter().map(|s| s.0).collect::<Vec<_>>(),
            finite.lift(start.0, &path).unwrap()
        );
        assert_eq!(*trace.last().unwrap(), (start.0, 1));
        let mut now = voices(start);
        let notes: Vec<_> = trace.iter().copied().map(voices).collect();
        for (step, &y) in path.iter().enumerate() {
            now = advance(now, keys[y]).unwrap();
            assert_eq!(notes[step + 1], now);
        }
        let reversed = lift.trace((start.0, 1), &back).unwrap();
        assert!(trace.iter().rev().eq(reversed.iter()));
        if notes[0] == score[0] {
            assert_eq!(notes, score);
            score_matches += 1;
            println!(
                "49 scored voicings, {:?} -> {:?} -> {:?}",
                notes[0], notes[12], notes[48]
            );
        }
    }
    assert_eq!(score_matches, 1);
    println!("8 ranks, forward +1, backward -1, empty 0, same finite map");

    let example = lift
        .edge(
            keys.binary_search(&[0, 1, 4, 7]).unwrap(),
            keys.binary_search(&[0, 1, 4, 8]).unwrap(),
        )
        .unwrap();
    assert_eq!(&example.permutation().images()[..4], &[1, 2, 3, 0]);
    assert_eq!(&example.offsets()[..4], &[0, 0, 0, 1]);
    // Change the actual representatives and independently permute the labels.
    let shifts: Vec<Vec<i64>> = (0..n)
        .map(|v| (0..8).map(|i| ((v + 3 * i) % 7) as i64 - 3).collect())
        .collect();
    let frames: Vec<_> = (0..n)
        .map(|v| {
            Permutation::new(
                (0..8)
                    .map(|r| ((1 + 2 * (v % 4)) * r + v + 1) % 8)
                    .collect(),
            )
            .unwrap()
        })
        .collect();
    let rebased = lift.rebase(&shifts).unwrap();
    let (relabeled, maps) = rebased.reframe(&frames).unwrap();
    let changed = IntegerConnection::new(&relabeled, maps).unwrap();
    let change = |(id, k): (usize, i64)| {
        let (v, r) = (id % n, id / n);
        (frames[v].images()[r] * n + v, k - shifts[v][r])
    };
    let recover = |(id, k): (usize, i64)| {
        let (v, r) = (id % n, id / n);
        let old = frames[v].inverse().images()[r];
        voices((old * n + v, k + shifts[v][old]))
    };
    for (v, y) in graph.arcs() {
        for i in 0..8 {
            let state = (i * n + v, -1);
            let after = changed.step(change(state), y).unwrap();
            assert_eq!(after, change(lift.step(state, y).unwrap()));
            assert_eq!(recover(after), advance(voices(state), keys[y]).unwrap());
        }
    }
    let lap = &path[..12];
    for i in 0..8 {
        let state = (i * n + x, 0);
        let old = lift.trace(state, &path).unwrap();
        let new = changed.trace(change(state), &path).unwrap();
        assert!(old.iter().copied().map(change).eq(new.iter().copied()));
        assert!(
            old.iter()
                .copied()
                .map(voices)
                .eq(new.iter().copied().map(recover))
        );
    }
    assert_eq!(rebased.walk(x, &path).unwrap(), up);
    assert_ne!(
        rebased.walk(x, lap).unwrap().offsets(),
        lift.walk(x, lap).unwrap().offsets()
    );
    // The comparison maps actual arrivals at the shared midpoint.
    let origin = (x, 0);
    let a = &lap[..6];
    let b: Vec<_> = lap[5..11].iter().rev().copied().collect();
    let midpoint = lap[5];
    let left = *lift.trace(origin, a).unwrap().last().unwrap();
    let right = *lift.trace(origin, &b).unwrap().last().unwrap();
    let ab = lift.compare(x, a, &b).unwrap();
    assert_eq!(ab.permutation(), &finite.compare(x, a, &b).unwrap());
    assert_eq!(ab.inverse().unwrap(), lift.compare(x, &b, a).unwrap());
    let (rank, k) = ab.apply(right.0 / n, right.1).unwrap();
    let borrowed = (rank * n + midpoint, k);
    assert_eq!(borrowed, left);
    assert_eq!(voices(right), [47, 53, 60, 68]);
    assert_eq!(voices(left), [48, 56, 65, 71]);
    assert_eq!(step(voices(right)), voices(borrowed));
    let back_b = &lap[6..];
    let plain = *lift.trace(right, back_b).unwrap().last().unwrap();
    let raised = *lift.trace(borrowed, back_b).unwrap().last().unwrap();
    assert_eq!(plain, origin);
    assert_eq!(voices(plain), [48, 55, 62, 69]);
    assert_eq!(voices(raised), [50, 57, 67, 72]);
    assert_eq!(voices(raised), step(score[0]));
    println!(
        "Midpoint {:?} -> {:?}, endings {:?} and {:?}",
        voices(right),
        voices(borrowed),
        voices(plain),
        voices(raised)
    );
    // The sum of the one-semitone moves around a loop is divisible by twelve.
    let signed = |v, y| {
        let t = seed(v, 0);
        let moved = advance(t, keys[y]).unwrap();
        moved.iter().sum::<i32>() - t.iter().sum::<i32>()
    };
    let fixed = Connection::new(
        &graph,
        &proj,
        graph.arcs().map(|(v, w)| (v, w, Permutation::identity(8))),
    )
    .unwrap();
    let basis = CycleBasis::new(&graph, Some(x)).unwrap();
    assert_eq!(basis.chords().len(), 373);
    for i in 0..373 {
        let cycle = basis.walk(i).unwrap();
        assert_eq!(cycle[0], x);
        let total: i32 = cycle.windows(2).map(|p| signed(p[0], p[1])).sum();
        assert_eq!(total % 12, 0);
        let turns = total / 12;
        let cycle = &cycle[1..];
        let map = lift.walk(x, cycle).unwrap();
        let alt = changed.walk(x, cycle).unwrap();
        assert_eq!(fixed.loop_map(x, cycle).unwrap(), Permutation::identity(8));
        for rank in 0..8 {
            let degree = rank as i32 % 4 + turns;
            let j = rank / 4 * 4 + degree.rem_euclid(4) as usize;
            let k = i64::from(degree.div_euclid(4));
            assert_eq!(map.apply(rank, 0).unwrap(), (j, k));
            let initial = change((rank * n + x, 0));
            let final_state = change((j * n + x, k));
            assert_eq!(
                alt.apply(initial.0 / n, initial.1).unwrap(),
                (final_state.0 / n, final_state.1)
            );
        }
    }
    let group = finite.holonomy(&basis, x, 4).unwrap();
    assert_eq!(group.order(), 4);
    assert_eq!(fixed.holonomy(&basis, x, 1).unwrap().order(), 1);
    let action = FiniteAction::new(&group, 8, Clone::clone).unwrap();
    let rotation = lift.walk(x, lap).unwrap();
    for i in 0..8 {
        let next = i / 4 * 4 + (i + 1) % 4;
        for j in 0..8 {
            let matches = action.transporters(i, j).unwrap().collect::<Vec<_>>();
            assert_eq!(matches.len(), usize::from(i / 4 == j / 4));
            if j == next {
                assert_eq!(matches, [rotation.permutation()]);
            }
            if j == i {
                assert_eq!(matches, [idle.permutation()]);
                assert_eq!(matches, [up.permutation()]);
            }
        }
    }
    println!("373 loops, 2984 signed rank predictions, groups 4 and 1, all 64 transporter queries");
    // The search policy uses the direction of a literal semitone change.
    let valid =
        |id, k| (-4..=4).contains(&k) && voices((id, k)).iter().all(|&v| (0..=127).contains(&v));
    let allow = |(id, _): (usize, i64), to| signed(id % n, to) == 1;
    let limit = 100_000;
    assert_eq!(finite.shortest_lift(x, x, 1).unwrap(), Some(vec![x]));
    assert_eq!(
        lift.shortest_lift_by(origin, origin, 1, valid, allow)
            .unwrap(),
        Some(vec![origin])
    );
    let find = |goal, expected: usize| {
        let route = lift
            .shortest_lift_by(origin, goal, limit, valid, allow)
            .unwrap()
            .unwrap();
        let notes = route.iter().copied().map(voices).collect::<Vec<_>>();
        assert_eq!(route[0], origin);
        assert_eq!(*route.last().unwrap(), goal);
        assert_eq!(route.len(), expected + 1);
        let delta = voices(goal).iter().sum::<i32>() - voices(origin).iter().sum::<i32>();
        assert_eq!(expected as i32, delta);
        for (pair, states) in notes.windows(2).zip(route.windows(2)) {
            assert_eq!(advance(pair[0], pc(pair[1])), Some(pair[1]));
            assert_eq!(pair[1].iter().sum::<i32>() - pair[0].iter().sum::<i32>(), 1);
            assert_eq!(lift.step(states[0], states[1].0 % n).unwrap(), states[1]);
        }
        notes
    };
    let successor = find(raised, 12);
    let octave = find((x, 1), 48);
    assert_eq!(successor[12], step(score[0]));
    assert_eq!(octave[48], score[48]);
    println!(
        "Search distances 0,12,48. Octave search differs from recorded route at {} arrivals",
        octave.iter().zip(&score).filter(|(a, b)| a != b).count()
    );
    // Reverse only base vertex IDs. Keep global IDs, source ranks, physical
    // actions, admissible states and goals unchanged. Ascending traversal
    // now breaks ties in the opposite physical order.
    let flip = |v: usize| n - 1 - v;
    let other = Graph::new(
        n,
        &graph
            .edges()
            .map(|(u, v)| (flip(u), flip(v)))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let new_proj = Projection::new(n, (0..8).flat_map(|_| (0..n).rev()).collect()).unwrap();
    let new_finite = Connection::new(
        &other,
        &new_proj,
        graph
            .arcs()
            .map(|(u, v)| (flip(u), flip(v), finite.edge(u, v).unwrap().clone())),
    )
    .unwrap();
    let new_lift = IntegerConnection::new(
        &new_finite,
        graph.arcs().map(|(u, v)| {
            (
                flip(u),
                flip(v),
                lift.edge(u, v).unwrap().offsets().to_vec(),
            )
        }),
    )
    .unwrap();
    let alt = new_lift
        .shortest_lift_by(origin, (x, 1), limit, valid, |s, y| allow(s, flip(y)))
        .unwrap()
        .unwrap();
    assert_eq!(alt.len(), 49);
    let alternate = alt.iter().copied().map(voices).collect::<Vec<_>>();
    assert_eq!(alternate[0], score[0]);
    assert_eq!(alternate[48], score[48]);
    for w in alt.windows(2) {
        assert_eq!(lift.step(w[0], w[1].0 % n).unwrap(), w[1]);
        assert!(allow(w[0], w[1].0 % n));
    }
    let different = alternate
        .iter()
        .zip(&octave)
        .filter(|(u, v)| u != v)
        .count();
    assert_eq!(different, 47);
    assert_eq!(octave, score);
    let repeated = alternate
        .iter()
        .zip(&octave)
        .filter(|(u, v)| pc(**u) == pc(**v))
        .count();
    assert_eq!(repeated, 2);
    let overlap = alternate[1..48]
        .iter()
        .filter(|v| octave[1..48].contains(v))
        .count();
    assert_eq!(overlap, 0);
    println!(
        "Common simultaneous pitch-class sets {repeated} including ends, internal registered overlap {overlap}"
    );
    println!(
        "Reverse tie order changes {different} arrivals. Shared indices {:?}",
        alternate
            .iter()
            .zip(&octave)
            .enumerate()
            .filter_map(|(i, (a, b))| (a == b).then_some(i))
            .collect::<Vec<_>>()
    );
    let reference =
        std::path::PathBuf::from(env::args_os().nth(2).unwrap()).with_extension("reference.mid");
    performance::play(&octave, &reference);
    performance::play(
        &alternate,
        std::path::Path::new(&env::args_os().nth(2).unwrap()),
    );
}
