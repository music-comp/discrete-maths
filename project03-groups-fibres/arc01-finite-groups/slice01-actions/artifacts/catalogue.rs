//! Compile against the unpacked candidate and the released mt-rs 0.8.0.
//! The actual mt-rs dependency continues to resolve its original registry copy.
use music_comp_discrete_maths::group::{FiniteAction, Permutation as P, PermutationGroup as G};
use music_comp_mt::quintal::{classify_all, enumerate_all, invert_transpose, orbit, transpose};
use std::collections::{BTreeMap, BTreeSet};

fn perm(images: impl IntoIterator<Item = usize>) -> P {
    P::new(images.into_iter().collect()).unwrap()
}
fn main() {
    let chords = enumerate_all();
    let catalogue = classify_all(&chords);
    assert_eq!((chords.len(), catalogue.len()), (228, 14));
    let pcs: BTreeMap<_, _> = chords
        .iter()
        .enumerate()
        .map(|(i, c)| (c.pcs(), i))
        .collect();
    let t = perm((0..12).map(|x| (x + 1) % 12));
    let i = perm((0..12).map(|x| (12 - x) % 12));
    let ti = G::new(12, &[t, i], 24).unwrap();
    let action = FiniteAction::new(&ti, chords.len(), |g| {
        perm(chords.iter().map(|c| {
            let mut image = c.pcs().map(|p| g.images()[p as usize] as u8);
            image.sort();
            pcs[&image]
        }))
    })
    .unwrap();
    let mut maps = BTreeSet::new();
    for n in 0..12u8 {
        for inverted in [false, true] {
            let g = perm((0..12).map(|x| (n as usize + if inverted { 12 - x } else { x }) % 12));
            let induced = action.induced(&g).unwrap();
            assert!(maps.insert(g.images().to_vec()));
            for (j, c) in chords.iter().enumerate() {
                let expected = if inverted {
                    invert_transpose(c, n)
                } else {
                    transpose(c, n)
                };
                assert_eq!(chords[induced.apply(j).unwrap()], expected);
            }
        }
    }
    assert_eq!(
        (
            ti.order(),
            maps.len(),
            action.image_size(),
            action.kernel().len()
        ),
        (24, 24, 24, 1)
    );
    let mut counts = BTreeMap::<usize, usize>::new();
    for members in catalogue.values() {
        let class: BTreeSet<_> = members.iter().map(|c| pcs[&c.pcs()]).collect();
        *counts.entry(class.len()).or_default() += 1;
        for &x in &class {
            let targets = action
                .orbit(x)
                .unwrap()
                .into_iter()
                .collect::<BTreeSet<_>>();
            assert_eq!(targets, class);
            assert_eq!(
                targets,
                orbit(&chords[x]).iter().map(|c| pcs[&c.pcs()]).collect()
            );
            assert_eq!(action.stabilizer(x).unwrap().len() * targets.len(), 24);
            for y in 0..chords.len() {
                let w = action.witness(x, y).unwrap();
                assert_eq!(w.is_some(), targets.contains(&y));
                if let Some(g) = w {
                    assert_eq!(action.induced(g).unwrap().apply(x), Some(y));
                }
            }
        }
    }
    assert_eq!(counts, BTreeMap::from([(6, 2), (12, 6), (24, 6)]));
    println!("T/I: 5472 images, 51984 witness queries, 228 stabilisers, orbit sizes {counts:?}");

    // Label each unordered pairing by the partner of slot zero.
    let s4 = G::new(4, &[perm([1, 2, 3, 0]), perm([1, 0, 2, 3])], 24).unwrap();
    let partitions = FiniteAction::new(&s4, 3, |g| {
        let source = g.inverse().images()[0];
        // With labels 00,01,10,11, XOR by the same nonzero mask pairs both dyads.
        perm((1..4).map(|mask| g.images()[source ^ mask] - 1))
    })
    .unwrap();
    assert_eq!(
        (
            s4.order(),
            partitions.stabilizer(0).unwrap().len(),
            partitions.kernel().len(),
            partitions.image_size()
        ),
        (24, 8, 4, 6)
    );
    for x in 0..3 {
        for y in 0..3 {
            let w = partitions.witness(x, y).unwrap().unwrap();
            assert_eq!(partitions.induced(w).unwrap().apply(x), Some(y));
        }
    }
    // Check the stabiliser by generators as well as its size. In stack order
    // C G D A, cyclic succession is C -> D -> G -> A -> C.
    let rho = perm([2, 3, 1, 0]);
    let sigma = perm([0, 1, 3, 2]);
    let square = rho.compose(&rho).unwrap();
    assert_ne!(square, P::identity(4));
    assert_eq!(square.compose(&square).unwrap(), P::identity(4));
    assert_eq!(sigma.compose(&sigma).unwrap(), P::identity(4));
    assert_eq!(
        sigma.compose(&rho).unwrap().compose(&sigma).unwrap(),
        rho.inverse()
    );
    let dihedral = G::new(4, &[rho, sigma], 8).unwrap();
    assert_eq!(
        dihedral.elements().iter().cloned().collect::<BTreeSet<_>>(),
        partitions.stabilizer(0).unwrap().into_iter().collect()
    );
    println!("The degree-four dihedral group is exactly the stabiliser of C-G / D-A.");
    let word = [0, 7, 2, 9];
    let i9 = perm((0..12).map(|x| (21 - x) % 12));
    let base = pcs[&[0, 2, 7, 9]];
    assert_eq!(action.induced(&i9).unwrap().apply(base), Some(base));
    let reversed = word.map(|p| i9.images()[p]);
    assert_eq!(reversed, [9, 2, 7, 0]);
    let slots = perm(reversed.map(|p| word.iter().position(|&q| q == p).unwrap()));
    assert_ne!(slots, P::identity(4));
    assert!(partitions.kernel().contains(&slots));
    println!(
        "I9 maps C G D A to A D G C. Slot permutation {:?} fixes all three unordered pairings.",
        slots.images()
    );
}
