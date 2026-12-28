//! Independent arithmetic for the Project11 planning questions. Rust 2024, std only.
//! Run from examples/four_returns on discrete-maths 9c5ac78.
//! The catalogue provides ordered seeds. Expand each in successor order.
//! Count group elements directly and identify physical carries by moving one
//! slot one semitone. The example files supply data, never a computed answer.
//! The count of edges with varying shifts depends on the chosen representatives.
use std::{collections::BTreeMap, fs};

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
    let mut cat = BTreeMap::<V, Vec<V>>::new();
    for line in fs::read_to_string("catalogue.txt").unwrap().lines() {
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
    let score: Vec<V> = fs::read_to_string("walk.txt")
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
    let opening = score[0];
    assert_eq!(opening, [48, 55, 62, 69]);
    let mut replay = opening;
    for j in 1..=48 {
        replay = advance(replay, pc(score[1 + (j - 1) % 12])).unwrap();
        assert_eq!(replay, score[j]);
    }
    assert_eq!(replay, opening.map(|p| p + 12));
    assert_eq!(score[12], step(opening));
    // Walk the same base edges twice, with and without the scalar step.
    let mut retrace = opening;
    for &arrival in score[6..12].iter().rev() {
        retrace = advance(retrace, pc(arrival)).unwrap();
    }
    assert_eq!(retrace, [47, 53, 60, 68]);
    let mut borrow = step(retrace);
    println!("midpoint {retrace:?} -> {borrow:?}");
    assert_eq!(borrow, score[6]);
    for &arrival in &score[7..=12] {
        let t = pc(arrival);
        retrace = advance(retrace, t).unwrap();
        borrow = advance(borrow, t).unwrap();
    }
    println!("endings {retrace:?} {borrow:?}");
    assert_eq!(retrace, opening);
    assert_eq!(borrow, score[12]);
    // Keep distinct acting elements even when they induce the same destination.
    let mut counts = BTreeMap::new();
    let mut total = 0;
    for &c in cat.keys() {
        let mut map = BTreeMap::new();
        for sign in [1, -1] {
            for t in 0..12 {
                let mut x = c.map(|v| (v * sign + t).rem_euclid(12));
                x.sort();
                assert!(cat.contains_key(&x));
                *map.entry(x).or_insert(0) += 1;
            }
        }
        for &n in map.values() {
            assert_eq!(n * map.len(), 24);
            *counts.entry(n).or_insert(0) += 1;
            total += n;
        }
    }
    println!("nonempty ordered pairs per multiplicity {counts:?}, {total} maps");
    assert_eq!(counts, BTreeMap::from([(1, 3456), (2, 864), (4, 72)]));
    assert_eq!(total, 5472);
    // Compare each physical arrival to all four representatives of its family.
    let mut diff = 0;
    let mut edges = 0;
    let mut saw_example = false;
    for (x, states) in &cat {
        for (y, targets) in &cat {
            if advance(states[0], *y).is_none() {
                continue;
            }
            edges += 1;
            let mut shifts = vec![];
            for (i, &v) in states.iter().enumerate() {
                let dest = advance(v, *y).unwrap();
                let hits: Vec<_> = targets
                    .iter()
                    .enumerate()
                    .filter_map(|(j, t)| {
                        let offset = dest[0] - t[0];
                        (i / 4 == j / 4 && offset % 12 == 0 && t.map(|p| p + offset) == dest)
                            .then_some((j, offset / 12))
                    })
                    .collect();
                assert_eq!(hits.len(), 1);
                assert_eq!(advance(dest, *x), Some(v));
                shifts.push(hits[0]);
            }
            let mut images = shifts.iter().map(|h| h.0).collect::<Vec<_>>();
            images.sort_unstable();
            assert_eq!(images, (0..8).collect::<Vec<_>>());
            if *x == [0, 1, 4, 7] && *y == [0, 1, 4, 8] {
                saw_example = true;
                assert_eq!(&shifts[..4], &[(1, 0), (2, 0), (3, 0), (0, 1)]);
            }
            if shifts.iter().any(|h| h.1 != shifts[0].1) {
                diff += 1;
                if diff == 1 {
                    println!("{x:?} -> {y:?} {shifts:?}")
                }
            }
        }
    }
    assert!(saw_example);
    assert_eq!((edges, diff), (1200, 290));
    println!("{edges} directed edges, {diff} vary by rank using raw successor representatives");
}
