//! Check both dyadic reading frames against the formal mt-rs catalogue.
use music_comp_mt::quintal::enumerate_all;
use std::collections::BTreeSet;

type Pair = [u8; 2];
type Edge = [Pair; 2];

fn sorted<T: Ord, const N: usize>(mut xs: [T; N]) -> [T; N] {
    xs.sort();
    xs
}

fn main() {
    let catalogue: BTreeSet<Edge> = enumerate_all()
        .into_iter()
        .map(|chord| {
            let [a, b, c, d] = chord.pcs();
            sorted([[a, c], [b, d]])
        })
        .collect();
    assert_eq!(catalogue.len(), 228);
    let mut pure = BTreeSet::new();
    for step in [7_u8, 5] {
        let mut edges = BTreeSet::new();
        for root in 0..12 {
            let dyad = |i: u8| sorted([i, (i + step) % 12]);
            let start = |i: u8| (root + i * step) % 12;
            let mut seen = BTreeSet::new();
            for offset in [0, 1] {
                let mut frame = BTreeSet::new();
                for i in (offset..12).step_by(2) {
                    let x = dyad(start(i));
                    let y = dyad(start(i + 2));
                    assert!(frame.insert(x));
                    assert!(seen.insert(x));
                    let edge = sorted([x, y]);
                    assert!(catalogue.contains(&edge));
                    edges.insert(edge);
                }
                assert_eq!(frame.len(), 6);
                assert_eq!(start(offset), start(offset + 12));
            }
            assert_eq!(seen.len(), 12);
        }
        assert_eq!(edges.len(), 12);
        if step == 7 {
            pure = edges;
        } else {
            assert_eq!(edges, pure);
        }
        println!(
            "Step {step}: 12 roots, two disjoint cycles of six per root, 12 distinct pure edges"
        );
    }

    let stack = [0, 7, 2, 9, 4, 11, 6];
    let ds: Vec<_> = stack.windows(2).map(|w| sorted([w[0], w[1]])).collect();
    let chord = |i: usize, j: usize| sorted([ds[i], ds[j]]);
    for i in 0..4 {
        assert!(pure.contains(&chord(i, i + 2)));
        println!(
            "Pure window starting at {}: {:?} + {:?}",
            stack[i],
            ds[i],
            ds[i + 2]
        );
    }
    let vertical = [2, 3, 4, 5].map(|j| {
        let edge = chord(0, j);
        if pure.contains(&edge) {
            "pure"
        } else if catalogue.contains(&edge) {
            "altered"
        } else {
            "outside"
        }
    });
    assert_eq!(vertical, ["pure", "altered", "outside", "altered"]);
    println!("Sextet, formal pairings against C G: {vertical:?}");
    for i in 2..5 {
        assert!(!catalogue.contains(&chord(i, i + 1)));
    }
    // Exercise in concert pitch, reduced to dyad indices in the seven-note stack.
    let phrase = [0, 1, 3, 4, 5, 2];
    let mut readings = Vec::new();
    for (i, &x) in phrase.iter().enumerate() {
        for (j, &y) in phrase.iter().enumerate().skip(i + 1) {
            if pure.contains(&chord(x, y)) {
                readings.push((i + 1, j + 1));
            }
        }
    }
    assert_eq!(readings, [(1, 6), (2, 3), (3, 5), (4, 6)]);
    println!("Exercise, all pure event pairs: {readings:?}");
}
