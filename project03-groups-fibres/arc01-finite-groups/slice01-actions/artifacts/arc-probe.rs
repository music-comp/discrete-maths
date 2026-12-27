//! Fresh arc composition probe by Sol High /root/sol_arc01.
//! Run as an external Cargo binary with unpacked candidate and real mt-rs.
use music_comp_discrete_maths::{
    finite::CyclicSet,
    group::{FiniteAction, Permutation, PermutationGroup},
};
use music_comp_mt::quintal::{classify_all, enumerate_all, invert_transpose, transpose};
use std::collections::{BTreeMap, BTreeSet};

fn p(xs: impl IntoIterator<Item = usize>) -> Permutation {
    Permutation::new(xs.into_iter().collect()).unwrap()
}
fn main() {
    let chords = enumerate_all();
    let classes = classify_all(&chords);
    let by_set: BTreeMap<_, _> = chords
        .iter()
        .enumerate()
        .map(|(i, c)| (c.pcs(), i))
        .collect();
    assert_eq!((chords.len(), by_set.len(), classes.len()), (228, 228, 14));
    // Two reflections generate the T/I group, giving a different discovery order.
    let ti = PermutationGroup::new(
        12,
        &[
            p((0..12).map(|x| (12 - x) % 12)),
            p((0..12).map(|x| (13 - x) % 12)),
        ],
        24,
    )
    .unwrap();
    let a = FiniteAction::new(&ti, chords.len(), |g| {
        p(chords.iter().map(|c| {
            let mut image = c.pcs().map(|x| g.apply(x as usize).unwrap() as u8);
            image.sort_unstable();
            by_set[&image]
        }))
    })
    .unwrap();
    let mut checked = 0;
    for n in 0..12u8 {
        for reflected in [false, true] {
            let g = p((0..12).map(|x| {
                if reflected {
                    (n as usize + 12 - x) % 12
                } else {
                    (n as usize + x) % 12
                }
            }));
            for (source, c) in chords.iter().enumerate() {
                let target = a.induced(&g).unwrap().apply(source).unwrap();
                let expected = if reflected {
                    invert_transpose(c, n)
                } else {
                    transpose(c, n)
                };
                assert_eq!(chords[target], expected);
                // Carry the same actual set through the pre-existing finite API.
                let set = CyclicSet::new(12, c.pcs().map(u32::from)).unwrap();
                let image = if reflected {
                    set.reflected(n as i64)
                } else {
                    set.translated(n as i64)
                };
                assert_eq!(image.points(), expected.pcs().map(u32::from));
                checked += 1;
            }
        }
    }
    let mut histogram = BTreeMap::<usize, usize>::new();
    let mut witness_count = 0;
    let mut reachable = 0;
    for members in classes.values() {
        let expected: BTreeSet<_> = members.iter().map(|c| by_set[&c.pcs()]).collect();
        *histogram.entry(expected.len()).or_default() += 1;
        for &source in &expected {
            assert_eq!(
                a.orbit(source)
                    .unwrap()
                    .into_iter()
                    .collect::<BTreeSet<_>>(),
                expected
            );
            let fixing = a.stabilizer(source).unwrap();
            assert_eq!(fixing.len() * expected.len(), 24);
            for target in 0..228 {
                let witness = a.witness(source, target).unwrap();
                assert_eq!(witness.is_some(), expected.contains(&target));
                if let Some(w) = witness {
                    reachable += 1;
                    let mut actual = chords[source]
                        .pcs()
                        .map(|x| w.apply(x as usize).unwrap() as u8);
                    actual.sort_unstable();
                    assert_eq!(actual, chords[target].pcs());
                }
                witness_count += 1;
            }
        }
    }
    assert_eq!(histogram, BTreeMap::from([(6, 2), (12, 6), (24, 6)]));
    assert_eq!((ti.order(), a.image_size(), a.kernel().len()), (24, 24, 1));
    // Pairings are fixed-point-free involutions on the four labels.
    let pairings = [[1, 0, 3, 2], [2, 3, 0, 1], [3, 2, 1, 0]];
    let s4 = PermutationGroup::new(4, &[p([0, 2, 3, 1]), p([1, 0, 2, 3])], 24).unwrap();
    let pairs = FiniteAction::new(&s4, 3, |g| {
        p(pairings.iter().map(|partner| {
            let inverse = g.inverse();
            let conjugate: Vec<_> = (0..4)
                .map(|x| g.apply(partner[inverse.apply(x).unwrap()]).unwrap())
                .collect();
            pairings
                .iter()
                .position(|candidate| candidate.as_slice() == conjugate)
                .unwrap()
        }))
    })
    .unwrap();
    assert_eq!(
        (
            s4.order(),
            pairs.stabilizer(0).unwrap().len(),
            pairs.kernel().len(),
            pairs.image_size()
        ),
        (24, 8, 4, 6)
    );
    let eight = pairs.stabilizer(0).unwrap();
    for x in &eight {
        for y in &eight {
            assert!(eight.contains(&x.compose(y).unwrap()));
        }
    }
    for x in 0..3 {
        for y in 0..3 {
            let w = pairs.witness(x, y).unwrap().unwrap();
            let q = p(pairings[x]);
            assert_eq!(
                w.compose(&q).unwrap().compose(&w.inverse()).unwrap(),
                p(pairings[y])
            );
        }
    }
    let i9 = p((0..12).map(|x| (21 - x) % 12));
    let word = [0, 7, 2, 9];
    let reversal = p(word.map(|x| {
        word.iter()
            .position(|&y| y == i9.apply(x).unwrap())
            .unwrap()
    }));
    assert_eq!(reversal.images(), [3, 2, 1, 0]);
    assert!(pairs.kernel().contains(&reversal));
    assert_eq!((checked, witness_count, reachable), (5472, 51984, 4392));
    println!(
        "fresh arc probe: {checked} real-mt/CyclicSet images; {witness_count} witness queries, {reachable} returned transformations applied to actual pitches; 14 classes; S4 24/8/4/6 via involution conjugation; I9 verified"
    );
}
