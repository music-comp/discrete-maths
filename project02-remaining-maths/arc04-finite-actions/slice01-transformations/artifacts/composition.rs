use music_comp_discrete_maths::{
    cyclic::{centred_distance, translate_with_carry, HalfTurn},
    finite::{try_chain, OrbitIndex},
};
use music_comp_mt::{
    chord::{Chord, Number, Quality},
    neo_riemannian::{self as nr, NROperation},
    note::Pitch,
    oth::OthSymbol,
    quintal::{self as q, BaseSpace, Orbit, PcChord},
};
use std::collections::BTreeSet;
fn main() {
    let word = [0_u8, 7, 2, 9];
    let set = PcChord::new(word).unwrap();
    let reflected = word.map(|p| (21 - p) % 12);
    assert_eq!(reflected, [9, 2, 7, 0]);
    assert_ne!(word, reflected);
    assert_eq!(q::invert_transpose(&set, 9), set);
    let a = OthSymbol::from_pitch_order(word.map(Pitch::from_u8)).unwrap();
    let b = OthSymbol::from_pitch_order(reflected.map(Pitch::from_u8)).unwrap();
    assert_eq!(a.open_dual(), b);
    let action: BTreeSet<_> = (0..12)
        .flat_map(|n| [q::transpose(&set, n), q::invert_transpose(&set, n)])
        .collect();
    assert_eq!(action.len(), 12);
    let index = OrbitIndex::new([(Orbit::Q777, set)], q::orbit);
    assert_eq!(index.members(&Orbit::Q777).unwrap(), &action);
    let graph = BaseSpace::new();
    let mut legal = Vec::new();
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    let chord = PcChord::new([a, b, c, d]).unwrap();
                    if chord.is_legal() {
                        legal.push(chord);
                    }
                }
            }
        }
    }
    assert_eq!(legal.len(), 228);
    assert_eq!(graph.len(), 228);
    for vertex in &legal {
        let pcs = vertex.pcs();
        let direct = legal
            .iter()
            .filter(|other| {
                let other = other.pcs();
                let gone: Vec<_> = pcs.iter().filter(|p| !other.contains(p)).collect();
                let new: Vec<_> = other.iter().filter(|p| !pcs.contains(p)).collect();
                gone.len() == 1
                    && new.len() == 1
                    && matches!(
                        (i16::from(*gone[0]) - i16::from(*new[0])).rem_euclid(12),
                        1 | 11
                    )
            })
            .count();
        assert_eq!(graph.degree(vertex), Some(direct));
        assert_eq!(q::classify_orbit(vertex).unwrap().degree(), direct);
    }
    assert_eq!(
        index.invariant(&Orbit::Q777, |c| graph.degree(c).unwrap()),
        Some(8)
    );
    assert_eq!(Orbit::Q777.degree(), Orbit::Q787.degree());
    assert_ne!(Orbit::Q777, Orbit::Q787);
    for (tie, expected) in [(HalfTurn::Negative, -6), (HalfTurn::Positive, 6)] {
        let d = centred_distance(12, 0, 6, tie).unwrap();
        assert_eq!(d, expected);
        assert_eq!(translate_with_carry(12, 0, d).unwrap().1, 6);
    }
    let chord = Chord::new(Pitch::from_u8(0), Quality::Major, Number::Triad);
    let success = nr::transform_chain(&chord, &[NROperation::R, NROperation::R]).unwrap();
    assert_eq!(success.len(), 3);
    assert_eq!(success[2], chord);
    let mut calls = Vec::new();
    let failure = try_chain(
        chord,
        [NROperation::R, NROperation::P, NROperation::L],
        |state, op| {
            calls.push(op);
            if state.quality() != Quality::Major {
                Err("minor state excluded")
            } else {
                nr::transform(state, op).map_err(|_| "invalid triad")
            }
        },
    )
    .unwrap_err();
    assert_eq!(failure.index, 1);
    assert_eq!(failure.error, "minor state excluded");
    assert_eq!(calls, [NROperation::R, NROperation::P]);
    println!("PASS exact integrated pair, I9 set and word, 12 images, 228 direct graph degrees, both half-turn signs, successful NR adapter and late partial failure with untouched suffix");
}
