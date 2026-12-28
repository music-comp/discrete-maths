//! Replay the actual score through the unpacked public API.
//! Seed expansion and physical movement adapted from planning/artifacts/check-musical-transport.rs.
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{Connection, IntegerConnection},
};
use std::{collections::BTreeMap, env, fs};
mod duet;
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
    duet::play(env::args_os().nth(2).unwrap().into());
}
