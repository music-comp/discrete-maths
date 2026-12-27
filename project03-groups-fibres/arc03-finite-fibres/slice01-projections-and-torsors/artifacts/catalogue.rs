//! Check the packaged fibre API against mt-rs 0.8.0's actual catalogue.
use music_comp_discrete_maths::{
    fibre::{Projection, Torsor},
    finite::CyclicSet,
    group::{FiniteAction, Permutation, PermutationGroup},
    traversal::{PeriodicScale, uniform_shift},
};
use music_comp_mt::{
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::*,
};
use std::collections::BTreeMap;
type Voices = [i64; 4];

fn equivalent(a: &Voices, b: &Voices) -> bool {
    uniform_shift(a, b).is_some_and(|d| d.rem_euclid(12) == 0)
}
fn shift(v: Voices, k: i64) -> Voices {
    let set = CyclicSet::new(12, v.map(|x| x.rem_euclid(12) as u32)).unwrap();
    let scale = PeriodicScale::new(&set, v[0]).unwrap();
    let moved = scale.map_voices(scale, &v, k, None).unwrap();
    std::array::from_fn(|i| moved[i].coordinate)
}
fn relative_index(pool: &[Voices], states: &[usize], target: Voices) -> usize {
    let hits: Vec<_> = states
        .iter()
        .copied()
        .filter(|&s| equivalent(&pool[s], &target))
        .collect();
    assert_eq!(hits.len(), 1);
    hits[0]
}
fn main() {
    let chords = enumerate_all();
    assert_eq!(chords.len(), 228);
    let ids: BTreeMap<_, _> = chords
        .iter()
        .enumerate()
        .map(|(i, c)| (c.pcs(), i))
        .collect();
    let mut pool = Vec::new();
    let mut pitch = Vec::new();
    let mut family = Vec::new();
    // Interleave states rather than giving each fibre consecutive IDs.
    for k in 0..4 {
        for (index, chord) in chords.iter().enumerate() {
            let quint = inversion_cycle(&quintal_root(chord, 3).unwrap()).unwrap()[k];
            let quart =
                quartal_inversion_cycle(&quartal_root(chord, 3).unwrap()).unwrap()[k].into_voiced();
            for (side, voiced) in [quint, quart].into_iter().enumerate() {
                let actual = ids[&voiced.to_pc_chord().unwrap().pcs()];
                assert_eq!(actual, index);
                pitch.push(actual);
                family.push(2 * actual + side);
                pool.push(voiced.pitches().map(i64::from));
            }
        }
    }
    let coarse = Projection::new(chords.len(), pitch).unwrap();
    let fine = Projection::new(chords.len() * 2, family).unwrap();
    assert_eq!((coarse.state_count(), fine.base_count()), (1824, 456));
    let roots = fine.first_section().unwrap();
    let thirds: Vec<_> = (0..fine.base_count())
        .map(|b| fine.fibre(b).unwrap()[2])
        .collect();
    let alternate = fine.section(&thirds).unwrap();
    let generator = Permutation::new(vec![1, 2, 3, 0]).unwrap();
    let rotations = PermutationGroup::new(4, &[generator], 4).unwrap();
    let mut pairs = 0;
    let mut coordinates = 0;
    for b in 0..coarse.base_count() {
        let all = coarse.fibre(b).unwrap();
        assert_eq!(all.len(), 8);
        for &state in all {
            let notes = pool[state];
            assert_eq!(coarse.project(state).unwrap(), b);
            assert_eq!(relative_index(&pool, all, notes.map(|x| x + 12)), state);
            for i in 0..4 {
                let mut solo = notes;
                solo[i] += 12;
                assert!(!equivalent(&notes, &solo));
                assert_eq!(notes.map(|x| x % 12), solo.map(|x| x % 12));
            }
        }
        // Derive the action from scalar movement, not a presumed order of slots.
        let action_for = |states: &[usize]| {
            FiniteAction::new(&rotations, states.len(), |g| {
                let steps = g.images()[0] as i64;
                Permutation::new(
                    states
                        .iter()
                        .map(|&s| {
                            let target = relative_index(&pool, states, shift(pool[s], steps));
                            states.iter().position(|&i| i == target).unwrap()
                        })
                        .collect(),
                )
                .unwrap()
            })
            .unwrap()
        };
        let both = action_for(all);
        assert_eq!(both.orbit(0).unwrap().len(), 4);
        assert!(Torsor::new(&coarse, b, &both).is_err());
        for side in 0..2 {
            let base = 2 * b + side;
            let states = fine.fibre(base).unwrap();
            let action = action_for(states);
            let torsor = Torsor::new(&fine, base, &action).unwrap();
            for section in [&roots, &alternate] {
                assert_eq!(
                    section
                        .projection()
                        .project(section.states()[base])
                        .unwrap(),
                    base
                );
            }
            for (k, &s) in states.iter().enumerate() {
                let expected = if side == 0 { k } else { (4 - k) % 4 };
                let from_seed = shift(pool[states[0]], expected as i64);
                let delta = if side == 1 && k != 0 { -12 } else { 0 };
                assert_eq!(from_seed.map(|x| x + delta), pool[s]);
                for (j, &t) in states.iter().enumerate() {
                    let movement = torsor.relative(s, t).unwrap();
                    let steps = movement.images()[0];
                    assert_eq!(
                        steps,
                        if side == 0 {
                            (j + 4 - k) % 4
                        } else {
                            (k + 4 - j) % 4
                        }
                    );
                    assert_eq!(torsor.apply(s, movement).unwrap(), t);
                    assert!(equivalent(&shift(pool[s], steps as i64), &pool[t]));
                    pairs += 1;
                    for &z in states {
                        let position = torsor.relative(z, s).unwrap();
                        let finish = torsor.relative(z, t).unwrap();
                        assert_eq!(movement.compose(position).unwrap(), *finish);
                        assert_eq!(torsor.apply(z, finish).unwrap(), t);
                        coordinates += 1;
                    }
                }
            }
        }
    }
    assert_eq!((pairs, coordinates), (7296, 29184));
    let mid = ids[&[0, 5, 8, 11]];
    let base = mid * 2;
    let states = fine.fibre(base).unwrap();
    let lo = relative_index(&pool, states, [47, 53, 60, 68]);
    let hi = relative_index(&pool, states, [48, 56, 65, 71]);
    assert_eq!(coarse.project(lo), coarse.project(hi));
    let action = FiniteAction::new(&rotations, 4, Clone::clone).unwrap();
    let frame = Torsor::new(&fine, base, &action).unwrap();
    assert_eq!(frame.relative(lo, hi).unwrap().images()[0], 1);
    assert_eq!(frame.relative(hi, lo).unwrap().images()[0], 3);
    assert_ne!(frame.relative(lo, hi), frame.relative(hi, hi));
    println!(
        "228 pitch sets, 456 family fibres, 1824 distinct selected states, {pairs} relative motions, {coordinates} origin checks, midpoint +1 and reverse +3"
    );
}
