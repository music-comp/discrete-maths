//! The sextet's missing bridge, from independent public APIs.
use music_comp_discrete_maths::{
    cyclic::{centred_distance, HalfTurn},
    finite::CyclicSet,
    geometry::{lift_steps, project, representative},
    graph::Graph,
    traversal::{DirectedPaths, Direction},
};
use music_comp_mt::{
    harmonize::{harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput},
    note::Pitch,
    oth::{DyadEvent, DyadPair, DyadSequence, DyadSpace, OthSymbol, PcDyad},
    quintal::{self, PcChord, VoicedChord},
};
use std::num::NonZeroUsize;

fn main() {
    let pc = |p| PcDyad::new(p).expect("valid fifth-family dyad");
    let cg = pc([0, 7]);
    let eb = pc([4, 11]);
    let space = DyadSpace::new();
    let dyads = space.dyads();
    let edges: Vec<_> = dyads
        .iter()
        .enumerate()
        .flat_map(|(i, &a)| {
            let space = &space;
            dyads
                .iter()
                .enumerate()
                .filter_map(move |(j, &b)| (i < j && space.chord(a, b).is_some()).then_some((i, j)))
        })
        .collect();
    let graph = Graph::new(dyads.len(), &edges).expect("valid graph");
    let index = |d| {
        dyads
            .iter()
            .position(|&x| x == d)
            .expect("catalogue member")
    };
    let common: Vec<_> = graph
        .common_neighbors(index(cg), index(eb))
        .unwrap()
        .into_iter()
        .map(|i| dyads[i])
        .collect();
    assert_eq!((dyads.len(), edges.len(), common.len()), (30, 228, 7));
    let pair: DyadPair = "C[5]|E[5]".parse().unwrap();
    let ranked = pair.lineages();
    assert_eq!(common, space.common_neighbours(cg, eb));
    assert_eq!(ranked.len(), common.len());
    let bridge = pc(ranked[0].shared);
    assert_eq!(bridge.pcs(), [2, 9]);
    assert_eq!(ranked[0].pure_count(), 2);
    assert!(ranked[1..].iter().all(|r| r.pure_count() == 0));
    assert!(common.contains(&bridge));
    for p in ranked[0].parents {
        let pcs = p.stack().pitch_classes_in_stack_order();
        assert!(pcs.windows(2).all(|w| (w[1] + 12 - w[0]) % 12 == 7));
    }
    println!(
        "C–G / E–B: {} connectors; D–A alone gives two pure stacks",
        common.len()
    );

    let held = space.holding(cg);
    let destination = pc([6, 11]);
    let routes = held.shortest_paths(bridge, destination).unwrap();
    let cuts = held.separators_between(bridge, destination).unwrap();
    assert_eq!(routes.len(), 8);
    assert_eq!(cuts, [pc([5, 10])]);
    for route in &routes {
        assert_eq!(route.len(), 7);
        assert_eq!(route[4], cuts[0]);
        for step in route.windows(2) {
            assert!(held.neighbours(step[0]).unwrap().contains(&step[1]));
        }
    }
    let route = routes
        .iter()
        .find(|r| {
            r.iter().map(|d| d.pcs()).eq([
                [2, 9],
                [3, 9],
                [4, 9],
                [5, 9],
                [5, 10],
                [5, 11],
                [6, 11],
            ])
        })
        .unwrap();
    println!(
        "Hold C–G: {} shortest routes of 6 moves; F–B♭ separates endpoints",
        routes.len()
    );
    println!(
        "One route: {:?}",
        route.iter().map(|d| d.pcs()).collect::<Vec<_>>()
    );

    // Explicit spans describe attacks in separate bars. D–A is initially inferred.
    let events = [cg, eb, bridge]
        .into_iter()
        .enumerate()
        .map(|(i, dyad)| DyadEvent {
            dyad,
            span: Some((i as u64 * 4)..(i as u64 * 4 + 3)),
            part: Some(0),
        });
    let sequence = DyadSequence::from_events(events).unwrap();
    let direct = space.analyse(&sequence, [0, 1]).unwrap();
    assert!(direct.chord.is_none());
    assert_eq!(direct.overlap, Some(false));
    let connectors = space.connectors(&sequence, [0, 1]).unwrap();
    let inferred = connectors
        .iter()
        .find(|c| c.lineage.shared == bridge.pcs())
        .unwrap();
    assert!(inferred.between.is_empty());
    let arrived = DyadSequence::new([cg, bridge, eb]);
    let heard = space.connectors(&arrived, [0, 2]).unwrap();
    assert_eq!(heard[0].lineage.shared, bridge.pcs());
    assert_eq!(heard[0].between, [1]);
    let [c, g] = cg.pcs();
    let [d, a] = bridge.pcs();
    let [e, b] = eb.pcs();
    let stack = [c, g, d, a, e, b, (b + 7) % 12];
    assert!(stack.windows(2).all(|w| (w[1] + 12 - w[0]) % 12 == 7));
    let frames = space.reading_frames(&stack).unwrap();
    assert_eq!(frames.len(), 2);
    assert!(frames[0].chords.iter().all(Option::is_some));
    let landmarks = DyadSequence::new([pc([2, 9]), pc([9, 4]), pc([4, 11]), pc([11, 6])]);
    // The explicit landmarks are valid dyads even where a comparison fails.
    let stride = space.at_stride(&landmarks, NonZeroUsize::new(2).unwrap());
    assert_eq!(stride.len(), 2);
    assert!(stride.iter().all(|r| r.is_pure()));
    assert!(space
        .implied_chords(&landmarks)
        .iter()
        .all(|r| r.chord.is_none()));
    println!("Timed C–G / E–B has no chord or overlap; D–A is inferred before its attack");
    println!(
        "Two finite frames from seven fifth-chain notes; {} stride-two readings",
        stride.len()
    );

    let initial = [
        48 + i64::from(c),
        48 + i64::from(g),
        60 + i64::from(d),
        60 + i64::from(a),
    ];
    let pcs = project(12, initial).unwrap().map(|p| p as u8);
    assert_eq!(pcs, [0, 7, 2, 9]);
    let chord = PcChord::new(pcs).unwrap();
    let reflected = pcs.map(|p| (21 - p) % 12);
    let finite = CyclicSet::new(12, pcs.map(u32::from)).unwrap();
    assert_eq!(finite.reflected(9), finite);
    assert_eq!(finite.reflected(9).points(), chord.pcs().map(u32::from));
    assert_eq!(quintal::invert_transpose(&chord, 9), chord);
    let symbols =
        [pcs, reflected].map(|p| OthSymbol::from_pitch_order(p.map(Pitch::from_u8)).unwrap());
    assert_eq!(symbols[0].open_dual(), symbols[1]);
    assert_eq!(centred_distance(12, 0, 6, HalfTurn::Negative), Ok(-6));
    let sorted = chord.pcs();
    let paths = DirectedPaths::<4>::new(|i, j| matches!((sorted[j] + 12 - sorted[i]) % 12, 6..=8));
    let first = paths.first().unwrap().map(|i| sorted[i]);
    assert_eq!(
        first,
        chord
            .quintal_stack()
            .unwrap()
            .pitch_classes_in_stack_order()
    );
    let lifts = lift_steps(12, initial, Direction::Forward, 0..=127, 4).unwrap();
    let mut voiced = VoicedChord::new(initial.map(|p| p as u8)).unwrap();
    for (i, &v) in lifts.iter().enumerate() {
        assert_eq!(voiced.pitches().map(i64::from), v);
        if i < 4 {
            voiced = quintal::t1(&voiced).unwrap();
        }
    }
    assert_eq!(lifts[4], initial.map(|p| p + 12));
    assert_eq!(
        representative(12, initial, 0),
        representative(12, lifts[4], 0)
    );
    println!("I9 reverses the stack, exchanging open duals. First legal path {first:?}; four lifts return one octave higher");

    let melody = [d, a, e, b].map(|p| 60 + p);
    let options = HarmonizeOptions {
        duality: DualityScope::QuintalOnly,
        k: 3,
        top_voice_offset: 0,
        melody_octave: 4,
    };
    let answers = harmonize_melody(MelodyInput::Pitches(melody.to_vec()), options).unwrap();
    assert_eq!(answers.len(), 3);
    assert!(answers
        .windows(2)
        .all(|w| w[0].total_movement() <= w[1].total_movement()));
    for (i, answer) in answers.iter().enumerate() {
        let voices: Vec<_> = answer.chords().iter().map(|c| c.pitches()).collect();
        assert!(voices.iter().map(|v| v[3]).eq(melody));
        let cost: u64 = voices
            .windows(2)
            .map(|w| {
                (0..4)
                    .map(|j| u64::from(w[0][j].abs_diff(w[1][j])))
                    .sum::<u64>()
            })
            .sum();
        assert_eq!(answer.total_movement(), cost);
        println!(
            "Harmonisation {}: movement {cost}, voices {voices:?}",
            i + 1
        );
    }
    println!("PASS");
}
