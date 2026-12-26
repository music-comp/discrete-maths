//! Independent quantitative challenge: pitch-class T/I must preserve compatibility.
//! Ordering is re-established lexically after a transformation; no ordered-stack
//! equivariance is assumed. Run as a bin in the isolated replay consumer.
use music_comp_mt::oth::{DyadSpace, PcDyad};
use std::collections::{BTreeMap, BTreeSet};

fn image(d: PcDyad, offset: u8, invert: bool) -> PcDyad {
    PcDyad::new(d.pcs().map(|p| {
        if invert {
            (offset + 12 - p) % 12
        } else {
            (offset + p) % 12
        }
    }))
    .expect("T/I preserves the formal dyad family")
}

fn main() {
    let s = DyadSpace::new();
    let mut checked = 0;
    let mut independent = 0;
    let mut histogram = BTreeMap::<usize, usize>::new();
    for &a in s.dyads() {
        for &b in s.dyads() {
            // Independently intersect a directly scanned edge relation, rather
            // than using neighbour intersection as the expected implementation.
            let expected: Vec<_> = s
                .dyads()
                .iter()
                .copied()
                .filter(|&c| s.chord(a, c).is_some() && s.chord(b, c).is_some())
                .collect();
            assert_eq!(s.common_neighbours(a, b), expected);
            independent += 1;
            *histogram.entry(expected.len()).or_default() += 1;
            for invert in [false, true] {
                for offset in 0..12 {
                    let mapped: BTreeSet<_> =
                        expected.iter().map(|&c| image(c, offset, invert)).collect();
                    let actual: BTreeSet<_> = s
                        .common_neighbours(image(a, offset, invert), image(b, offset, invert))
                        .into_iter()
                        .collect();
                    assert_eq!(
                        actual, mapped,
                        "offset {offset} inversion {invert} {a:?} {b:?}"
                    );
                    // A formal edge's unordered parent set must transform too;
                    // a lexically chosen ordered stack has a separate policy.
                    let parent = s.chord(a, b).map(|c| {
                        c.pcs()
                            .into_iter()
                            .map(|p| {
                                if invert {
                                    (offset + 12 - p) % 12
                                } else {
                                    (offset + p) % 12
                                }
                            })
                            .collect::<BTreeSet<_>>()
                    });
                    let actual = s
                        .chord(image(a, offset, invert), image(b, offset, invert))
                        .map(|c| c.pcs().into_iter().collect::<BTreeSet<_>>());
                    assert_eq!(actual, parent);
                    checked += 1;
                }
            }
        }
    }
    assert_eq!((independent, checked), (900, 21600));
    println!("PASS: {independent} direct edge-intersection comparisons, {checked} T/I connector and parent-set comparisons; common-neighbour histogram {histogram:?}");
}
