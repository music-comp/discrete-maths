use music_comp_discrete_maths::{
    geometry::{align, lift, lift_steps, project, representative, GeometryError},
    traversal::{DirectedPaths, Direction},
};
use music_comp_mt::quintal::{self as q, PcChord, QuintalError, VoicedChord};
fn direct(points: [i64; 4], forward: bool) -> [i64; 4] {
    points.map(|p| {
        let distance = points
            .iter()
            .filter(|&&other| (other - p).rem_euclid(12) != 0)
            .map(|&other| {
                if forward {
                    (other - p).rem_euclid(12)
                } else {
                    (p - other).rem_euclid(12)
                }
            })
            .min()
            .unwrap();
        p + if forward { distance } else { -distance }
    })
}
fn main() {
    let seed = [36, 55, 62, 81];
    let residues = project(12, seed).unwrap();
    assert_eq!(residues, [0, 7, 2, 9]);
    let set = PcChord::new(residues.map(|x| x as u8)).unwrap();
    let sorted = set.pcs();
    for (low, high, expected) in [
        (6, 8, set.quintal_stack().unwrap()),
        (4, 6, set.quartal_stack().unwrap()),
    ] {
        let paths = DirectedPaths::<4>::new(|a, b| {
            (low..=high).contains(&((sorted[b] + 12 - sorted[a]) % 12))
        });
        assert_eq!(
            paths.first().unwrap().map(|i| sorted[i]),
            expected.pitch_classes_in_stack_order()
        );
    }
    assert_eq!(representative(12, seed, 2).unwrap(), [-24, -5, 2, 21]);
    assert_ne!(
        representative(12, seed, 0).unwrap(),
        representative(12, [36, 55, 62, 69], 0).unwrap()
    );
    let mut cases = 0;
    for anchor in 0..4 {
        for target in [0, 31, 64, 100, 127] {
            let want = seed.map(|p| p + target - seed[anchor]);
            let got = align(seed, anchor, target, 0..=127);
            if let Some(index) = want.iter().position(|&p| !(0..=127).contains(&p)) {
                assert_eq!(
                    got,
                    Err(GeometryError::OutOfBounds {
                        index,
                        coordinate: i128::from(want[index])
                    })
                );
                continue;
            }
            let points = got.unwrap();
            assert_eq!(points, want);
            assert_eq!(
                representative(12, points, anchor).unwrap(),
                points.map(|p| p - target.div_euclid(12) * 12)
            );
            let placed_set = PcChord::new(points.map(|p| p.rem_euclid(12) as u8)).unwrap();
            let chord = VoicedChord::new(points.map(|p| p as u8)).unwrap();
            for (direction, forward) in [(Direction::Forward, true), (Direction::Backward, false)] {
                let mut state = points;
                for step in 1..=4 {
                    let want = direct(state, forward);
                    let generic = lift(12, state, direction, 0..=127);
                    let musical = if forward {
                        q::t1(&VoicedChord::new(state.map(|p| p as u8)).unwrap())
                    } else {
                        q::t_minus1(&VoicedChord::new(state.map(|p| p as u8)).unwrap())
                    };
                    if let Some(index) = want.iter().position(|&p| !(0..=127).contains(&p)) {
                        assert_eq!(
                            generic,
                            Err(GeometryError::OutOfBounds {
                                index,
                                coordinate: i128::from(want[index])
                            })
                        );
                        assert_eq!(
                            musical,
                            Err(QuintalError::MidiPitchOutOfRange {
                                voice: index,
                                pitch: want[index] as i16
                            })
                        );
                        assert_eq!(
                            lift_steps(12, points, direction, 0..=127, step)
                                .unwrap_err()
                                .step,
                            step
                        );
                        break;
                    }
                    let musical = musical.unwrap();
                    state = generic.unwrap();
                    assert_eq!(state, want);
                    assert_eq!(musical.pitches().map(i64::from), state);
                    assert_eq!(q::project(&musical), Ok(placed_set));
                    let inverse = if forward {
                        Direction::Backward
                    } else {
                        Direction::Forward
                    };
                    assert_eq!(
                        lift(12, state, inverse, 0..=127).unwrap(),
                        direct(state, !forward)
                    );
                    if step == 4 {
                        assert_eq!(state, points.map(|p| p + if forward { 12 } else { -12 }));
                    }
                }
            }
            assert_eq!(q::project(&chord), Ok(placed_set));
            cases += 1;
        }
    }
    let high = [96, 103, 110, 117];
    let chord = VoicedChord::new(high.map(|p| p as u8)).unwrap();
    let states = q::inversion_cycle(&chord).unwrap();
    assert_eq!(states[3].pitches(), [105, 110, 120, 127]);
    assert_eq!(
        lift_steps(12, high, Direction::Forward, 0..=127, 3).unwrap(),
        states.map(|v| v.pitches().map(i64::from))
    );
    assert_eq!(
        q::t1(&states[3]),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 129
        })
    );
    // Original position wins even when coordinate order is arbitrary.
    assert_eq!(
        align([127, 0, 125, 1], 1, 3, 0..=127),
        Err(GeometryError::OutOfBounds {
            index: 0,
            coordinate: 130
        })
    );
    println!("Independent arc composition passed: both path families, {cases} placements, both lift directions, octave returns, wide spacing, original-index failures and finite-cycle cutoff.");
}
