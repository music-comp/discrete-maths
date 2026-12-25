//! Two missing thirds. Identify the two relative pairs, then verify the concert-pitch score.
use music_comp_discrete_maths::{
    cyclic::{centred_distance, HalfTurn},
    finite::{try_chain, OrbitIndex},
};
use music_comp_mt::{
    chord::{Chord, Number, Quality},
    neo_riemannian::{transform_chain, NROperation::R},
    note::Pitch,
    oth::OthSymbol,
    quintal::{self, BaseSpace, Orbit, PcChord},
};
use std::collections::BTreeSet;

fn triads(pcs: &[u8]) -> Vec<Chord> {
    let mut found = vec![];
    for root in 0..12 {
        for quality in [Quality::Major, Quality::Minor] {
            let chord = Chord::new(Pitch::from_u8(root), quality, Number::Triad);
            if chord
                .pitch_classes_in_chord_order()
                .iter()
                .all(|p| pcs.contains(p))
            {
                found.push(chord);
            }
        }
    }
    found
}

fn main() {
    let word = [0u8, 7, 2, 9];
    let source = PcChord::new(word).unwrap();
    let other = word.map(|x| (21 - x) % 12);
    assert_eq!(other, [9, 2, 7, 0]);
    assert_eq!(quintal::invert_transpose(&source, 9), source);
    let symbols =
        [word, other].map(|w| OthSymbol::from_pitch_order(w.map(Pitch::from_u8)).unwrap());
    assert_eq!(symbols[0].open_dual(), symbols[1]);
    let catalogue = OrbitIndex::new([(Orbit::Q777, source)], quintal::orbit);
    assert_eq!(catalogue.members(&Orbit::Q777).unwrap().len(), 12);
    let space = BaseSpace::new();
    assert_eq!(
        catalogue.invariant(&Orbit::Q777, |c| space.degree(c).unwrap()),
        Some(8)
    );
    assert_eq!(centred_distance(12, 0, 6, HalfTurn::Negative), Ok(-6));
    assert_eq!(centred_distance(12, 0, 6, HalfTurn::Positive), Ok(6));

    assert!(triads(&word).is_empty());
    let mut pairs = vec![];
    let mut counts = vec![];
    for x in 0..12 {
        if word.contains(&x) {
            continue;
        }
        let mut pool = word.to_vec();
        pool.push(x);
        let choices = triads(&pool);
        counts.push((x, choices.len()));
        if let [a, b] = choices.as_slice() {
            let trace = transform_chain(a, &[R]).unwrap();
            assert_eq!(&trace[1], b);
            pairs.push((x, trace));
        }
    }
    assert_eq!(
        counts,
        [
            (1, 0),
            (3, 1),
            (4, 2),
            (5, 2),
            (6, 1),
            (8, 0),
            (10, 1),
            (11, 1)
        ]
    );
    println!(
        "Thirds {} and {}. Triad counts {counts:?}",
        symbols[0], symbols[1]
    );
    let failures = try_chain(word.to_vec(), [4u8, 4, 5], |set, pitch| {
        if set.contains(&pitch) {
            return Err(pitch);
        }
        let mut next = set.clone();
        next.push(pitch);
        Ok(next)
    })
    .unwrap_err();
    assert_eq!((failures.index, failures.error), (1, 4));
    // Concert MIDI reflection x -> 117 - x projects to I9. The first four notes
    // enter in order. The sustained third joins, then two triads answer.
    let bars: [&[u8]; 4] = [
        &[48, 55, 62, 69],
        &[48, 55, 62, 69, 64],
        &[48, 55, 64],
        &[48, 57, 64],
    ];
    for (side, (extra, pair)) in pairs.iter().enumerate() {
        for (i, bar) in bars.iter().enumerate() {
            let notes: Vec<_> = bar
                .iter()
                .map(|&n| if side == 0 { n } else { 117 - n })
                .collect();
            let pcs: Vec<_> = notes.iter().map(|n| n % 12).collect();
            match i {
                0 => assert_eq!(pcs, [word, other][side]),
                1 => assert_eq!(pcs[4], *extra),
                _ => assert_eq!(
                    pcs.iter().copied().collect::<BTreeSet<_>>(),
                    pair[i - 2]
                        .pitch_classes_in_chord_order()
                        .into_iter()
                        .collect()
                ),
            }
            println!(
                "Mirror {} {}",
                4 * side + i,
                notes
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
}
