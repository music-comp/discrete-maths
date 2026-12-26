//! Compare the four phrase endings in Four Returns with the two libraries.
use music_comp_discrete_maths::{
    geometry::{align, lift, lift_steps, project, representative, GeometryError},
    traversal::{
        DirectedPaths,
        Direction::{Backward, Forward},
    },
};
use music_comp_mt::{
    oth::OthSymbol,
    quintal::{self as q, PcChord, QuintalError, VoicedChord},
};

fn main() {
    let initial = [48_i64, 55, 62, 69];
    let pcs = project(12, initial).unwrap();
    assert_eq!(pcs, [0, 7, 2, 9]);
    let set = PcChord::new(pcs.map(|x| x as u8)).unwrap();
    let sorted = set.pcs();
    let graph = DirectedPaths::<4>::new(|i, j| matches!((sorted[j] + 12 - sorted[i]) % 12, 6..=8));
    let path = graph.paths().next().unwrap();
    assert_eq!(
        path.map(|i| sorted[i]),
        set.quintal_stack().unwrap().pitch_classes_in_stack_order()
    );
    assert_eq!(path, [0, 2, 1, 3]);

    let trace = lift_steps(12, initial, Forward, 0..=127, 4).unwrap();
    let mut played = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert_eq!(trace.len(), 5);
    for (lap, &coordinates) in trace.iter().enumerate() {
        assert_eq!(played.pitches().map(i64::from), coordinates);
        assert_eq!(q::project(&played), Ok(set));
        let symbol = OthSymbol::try_from(played).unwrap();
        println!("Return {lap} {coordinates:?} {symbol}");
        if lap < 4 {
            played = q::t1(&played).unwrap();
        }
    }
    let end = trace[4];
    assert_eq!(end, [60, 67, 74, 81]);
    assert_eq!(representative(12, initial, 0), representative(12, end, 0));
    assert_ne!(
        representative(12, initial, 0),
        representative(12, trace[1], 0)
    );
    let mut backwards = lift_steps(12, end, Backward, 0..=127, 4).unwrap();
    backwards.reverse();
    assert_eq!(trace, backwards);
    assert_eq!(lift(12, trace[1], Backward, 0..=127).unwrap(), initial);

    // There is room for a complete inversion cycle but no fourth move.
    let high = align(initial, 3, 117, 0..=127).unwrap();
    let safe = lift_steps(12, high, Forward, 0..=127, 3).unwrap();
    let musical = q::inversion_cycle(&VoicedChord::new(high.map(|p| p as u8)).unwrap()).unwrap();
    assert_eq!(safe, musical.map(|v| v.pitches().map(i64::from)));
    assert_eq!(safe[3], [105, 110, 120, 127]);
    let failure = lift_steps(12, high, Forward, 0..=127, 4).unwrap_err();
    assert_eq!(failure.step, 4);
    assert_eq!(
        failure.error,
        GeometryError::OutOfBounds {
            index: 3,
            coordinate: 129
        }
    );
    assert_eq!(
        q::t1(&musical[3]),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 129
        })
    );
    println!("Four states fit. Step 4 fails at MIDI 129.");
}
