//! Independent check of the archived orbit table. No dependence on either package.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
fn mask(p: [usize; 4]) -> u16 {
    p.into_iter().fold(0, |m, i| m | (1 << (i % 12)))
}
fn main() {
    let mut vertices = BTreeSet::new();
    for r in 0..12 {
        for a in 6..=8 {
            for b in 6..=8 {
                for c in 6..=8 {
                    let v = mask([r, r + a, r + a + b, r + a + b + c]);
                    if v.count_ones() == 4 {
                        vertices.insert(v);
                    }
                }
            }
        }
    }
    let mut degree = BTreeMap::new();
    for &v in &vertices {
        let mut exits = BTreeSet::new();
        for i in 0..12 {
            if v & (1 << i) != 0 {
                for step in [1, 11] {
                    let w = (v ^ (1 << i)) | (1 << ((i + step) % 12));
                    if vertices.contains(&w) {
                        exits.insert(w);
                    }
                }
            }
        }
        degree.insert(v, exits.len());
    }
    assert_eq!(vertices.len(), 228);
    assert_eq!(degree.values().sum::<usize>(), 1200);
    let mut seen = BTreeSet::new();
    let mut count = 0;
    for line in fs::read_to_string(env::args().nth(1).unwrap())
        .unwrap()
        .lines()
        .filter(|l| l.starts_with("| Q"))
    {
        let row: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        if row.len() != 6 || row[0].len() != 4 || !row[0][1..].bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let mut pcs = [0; 4];
        for (i, d) in row[0].bytes().skip(1).enumerate() {
            pcs[i + 1] = (pcs[i] + usize::from(d - b'0')) % 12;
        }
        pcs.sort();
        let mut gaps: [usize; 4] = std::array::from_fn(|i| (12 + pcs[(i + 1) % 4] - pcs[i]) % 12);
        let mut rotations = BTreeSet::new();
        for _ in 0..4 {
            rotations.insert(gaps);
            gaps.rotate_left(1);
        }
        gaps.sort();
        assert_eq!(
            gaps.as_slice(),
            row[5]
                .split_whitespace()
                .map(|s| s.parse::<usize>().unwrap())
                .collect::<Vec<_>>()
        );
        let mut orbit = BTreeSet::new();
        for k in 0..12 {
            for sign in [1, 11] {
                orbit.insert(mask(pcs.map(|p| k + sign * p)));
            }
        }
        assert_eq!(rotations.len().to_string(), row[4]);
        assert_eq!(orbit.len().to_string(), row[1]);
        for v in orbit {
            assert!(seen.insert(v));
            assert_eq!(degree[&v].to_string(), row[2]);
        }
        count += 1;
    }
    assert_eq!(count, 14);
    assert_eq!(seen, vertices);
    println!(
        "14 disjoint orbits, sizes, degrees, gaps and rotations verified. 228 vertices, 1200 directed adjacencies."
    );
}
