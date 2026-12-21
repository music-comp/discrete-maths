//! An experiment on the OTH graph, using music-comp-mt 0.7.2.
//! Run from the root of the mt-rs checkout, with this file saved as transport.rs elsewhere.
//! cargo build --locked -p music-comp-mt
//! rustc --edition 2021 -L dependency=target/debug/deps --extern music_comp_mt=target/debug/libmusic_comp_mt.rlib /path/to/transport.rs -o /tmp/transport
//! /tmp/transport
//! Each row of pitches is in physical voice order, in MIDI units.
//! The representative register avoids the ends of the finite MIDI range.
use music_comp_mt::{
    oth::OthSymbol,
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::*,
};
use std::collections::{HashSet, VecDeque};
// Along one base edge, keep the three common pitches and move the fourth by one semitone.
fn carry(x: VoicedChord, to: PcChord) -> VoicedChord {
    let mut p = x.pitches();
    let i = p
        .iter()
        .position(|v| !to.pcs().contains(&(v % 12)))
        .unwrap();
    let new_pc = to
        .pcs()
        .into_iter()
        .find(|pc| !x.to_pc_chord().unwrap().pcs().contains(pc))
        .unwrap();
    if new_pc == (p[i] + 1) % 12 {
        p[i] += 1;
    } else {
        p[i] -= 1;
    }
    let y = VoicedChord::new(p).unwrap();
    assert_eq!(y.to_pc_chord().unwrap(), to);
    y
}
// Equality up to a single, common integral number of octaves.
fn same(a: VoicedChord, b: VoicedChord) -> bool {
    let d = i16::from(a.pitches()[0]) - i16::from(b.pitches()[0]);
    d % 12 == 0
        && a.pitches()
            .iter()
            .zip(b.pitches())
            .all(|(&p, q)| i16::from(p) - i16::from(q) == d)
}
fn main() {
    let b = BaseSpace::new();
    let mut edges = 0;
    let mut checks = 0;
    assert!(b.is_connected());
    for &x in b.chords() {
        let q = inversion_cycle(&quintal_root(&x, 3).unwrap()).unwrap();
        let f = quartal_inversion_cycle(&quartal_root(&x, 3).unwrap())
            .unwrap()
            .map(|v| v.into_voiced());
        for &j in b.neighbors(&x).unwrap() {
            let y = b.chords()[j];
            edges += 1;
            let qt = inversion_cycle(&quintal_root(&y, 3).unwrap()).unwrap();
            let ft = quartal_inversion_cycle(&quartal_root(&y, 3).unwrap())
                .unwrap()
                .map(|v| v.into_voiced());
            for (source, target) in [(q, qt), (f, ft)] {
                for v in source {
                    let w = carry(v, y);
                    assert_eq!(target.iter().filter(|&&z| same(w, z)).count(), 1);
                    assert_eq!(carry(w, x), v);
                    assert_eq!(t1(&w).unwrap(), carry(t1(&v).unwrap(), y));
                    assert_eq!(
                        OthSymbol::try_from(v).unwrap().stack().kind(),
                        OthSymbol::try_from(w).unwrap().stack().kind()
                    );
                    assert_eq!(l1_distance(&v, &w), 1);
                    checks += 1;
                }
            }
        }
    }
    println!(
        "{} vertices, {} edges, {} directed voicing checks, cycle rank {}",
        b.len(),
        edges / 2,
        checks,
        edges / 2 + 1 - b.len()
    );
    assert_eq!((b.len(), edges, checks), (228, 1200, 9600));
    let start = VoicedChord::new([48, 55, 62, 69]).unwrap();
    let mut queue = VecDeque::from([vec![start]]);
    let mut seen = HashSet::from([start]);
    while let Some(path) = queue.pop_front() {
        let v = *path.last().unwrap();
        if v == t1(&start).unwrap() {
            assert_eq!(path.len(), 13);
            // Repeat the sequence of base vertices. Which physical voice moves changes on each lap.
            let mut current = start;
            println!(
                "0 0 {:?} {}",
                start.pitches(),
                OthSymbol::try_from(start).unwrap()
            );
            for lap in 1..=4 {
                let before = current;
                for (step, x) in path.iter().enumerate().skip(1) {
                    current = carry(current, x.to_pc_chord().unwrap());
                    println!(
                        "{lap} {step} {:?} {}",
                        current.pitches(),
                        OthSymbol::try_from(current).unwrap()
                    );
                }
                assert_eq!(current, t1(&before).unwrap());
            }
            assert_eq!(current.pitches(), [60, 67, 74, 81]);
            return;
        }
        for &j in b.neighbors(&v.to_pc_chord().unwrap()).unwrap() {
            let w = carry(v, b.chords()[j]);
            if path.len() < 13
                && w.pitches().iter().zip(v.pitches()).all(|(a, b)| *a >= b)
                && seen.insert(w)
            {
                let mut next = path.clone();
                next.push(w);
                queue.push_back(next);
            }
        }
    }
    panic!("no ascending path");
}
