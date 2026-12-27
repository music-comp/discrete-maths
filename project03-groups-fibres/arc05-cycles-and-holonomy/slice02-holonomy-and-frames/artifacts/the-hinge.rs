//! The Hinge · piano and vibraphone. Three passes over two squares.
//! Choose three scalar voicings above each set as a small experimental fibre.
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::Permutation,
    transport::Connection,
};
use music_comp_mt::quintal::{VoicedChord, inversion_cycle, is_adjacent, l1_distance};
type Notes = [u8; 4];
fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
    TrackEvent {
        delta: delta.into(),
        kind,
    }
}
fn main() {
    let seeds = [
        [48, 55, 62, 69],
        [48, 56, 62, 69],
        [48, 56, 62, 70],
        [48, 55, 62, 70],
        [47, 55, 62, 69],
        [47, 55, 61, 69],
        [48, 55, 61, 69],
    ]
    .map(|v| VoicedChord::new(v).unwrap());
    let pcs = seeds.map(|v| v.to_pc_chord().unwrap());
    assert!(pcs.iter().all(|x| x.is_legal()));
    let lifts = seeds.map(|s| inversion_cycle(&s).unwrap());
    let g = Graph::new(
        7,
        &[
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (0, 4),
            (4, 5),
            (5, 6),
            (6, 0),
        ],
    )
    .unwrap();
    for (x, y) in g.edges() {
        assert!(is_adjacent(&pcs[x], &pcs[y]));
        for (left, right) in lifts[x].iter().zip(&lifts[y]).take(3) {
            assert_eq!(l1_distance(left, right), 1);
        }
    }
    let projection = Projection::new(7, (0..7).cycle().take(21).collect()).unwrap();
    let basis = CycleBasis::new(&g, Some(0)).unwrap();
    let make = |swaps: bool| {
        Connection::new(
            &g,
            &projection,
            g.arcs().map(|(u, v)| {
                let mut labels = vec![0, 1, 2];
                if swaps {
                    match (u.min(v), u.max(v)) {
                        (0, 3) => labels.swap(0, 1),
                        (0, 6) => labels.swap(1, 2),
                        _ => {}
                    }
                }
                (u, v, Permutation::new(labels).unwrap())
            }),
        )
        .unwrap()
    };
    let plain = make(false);
    let hinge = make(true);
    let w = [0, 1, 2, 3, 0, 4, 5, 6, 0, 3, 2, 1, 0, 6, 5, 4, 0];
    let mut rev = w;
    rev.reverse();
    assert_eq!(basis.counts(0, &w[1..]).unwrap(), vec![0; 8]);
    let trace = |rule: &Connection<'_>, start: usize, sequence: &[usize]| {
        let path = rule.lift(start, &sequence[1..]).unwrap();
        let ranks: Vec<_> = path.iter().step_by(4).map(|s| s / 7).collect();
        println!("home ranks {ranks:?}");
        let notes: Vec<Notes> = path
            .iter()
            .map(|&s| lifts[s % 7][s / 7].pitches())
            .collect();
        (ranks, notes)
    };
    let (a, first) = trace(&plain, 0, &w);
    let (b, second) = trace(&hinge, 0, &w);
    let (c, third) = trace(&hinge, 7, &rev);
    assert_eq!(a, [0; 5]);
    assert_eq!(b, [0, 1, 2, 2, 1]);
    assert_eq!(c, [1, 2, 2, 1, 0]);
    assert!(third.iter().eq(second.iter().rev()));
    assert_eq!(second[16], [50, 57, 67, 72]); // D3 A3 G4 C5
    assert_eq!(third[16], [48, 55, 62, 69]); // Back to C3 G3 D4 A4
    assert_eq!(
        second.iter().step_by(4).map(|c| c[0]).collect::<Vec<_>>(),
        [48, 50, 55, 55, 50]
    );
    let score = [first, second, third];
    // The two connections give distinct groups on the same graph.
    assert_eq!(plain.holonomy(&basis, 0, 1).unwrap().order(), 1);
    assert_eq!(hinge.holonomy(&basis, 0, 6).unwrap().order(), 6);
    let h = hinge.loop_map(0, &w[1..]).unwrap();
    assert_eq!(h.images(), [1, 2, 0]);
    assert_eq!(hinge.loop_map(0, &rev[1..]).unwrap(), h.inverse());
    let mut frames = hinge.tree_frames(&basis).unwrap();
    // A nontrivial change at home also tests the direction of relabelling.
    frames[0] = Permutation::new(vec![1, 0, 2]).unwrap();
    let changed = hinge.reframe(&frames).unwrap();
    assert_eq!(changed.loop_map(0, &w[1..]).unwrap().images(), [2, 0, 1]);
    for (rule_start, word) in [(0, &w), (7, &rev)] {
        let new_start = frames[0].images()[rule_start / 7] * 7;
        let original = hinge.lift(rule_start, &word[1..]).unwrap();
        let renamed = changed.lift(new_start, &word[1..]).unwrap();
        for ((&a, &b), &vertex) in original.iter().zip(&renamed).zip(word) {
            let old = frames[vertex].inverse().images()[b / 7];
            assert_eq!(old, a / 7);
            assert_eq!(lifts[vertex][old].pitches(), lifts[vertex][a / 7].pitches());
        }
    }
    render(&score);
}
fn render(score: &[Vec<Notes>; 3]) {
    const Q: u32 = 480;
    const SPAN: u32 = 20 * Q;
    const END: u32 = 3 * SPAN;
    let meta = |x| TrackEventKind::Meta(x);
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    smf.tracks.push(vec![
        event(0, meta(MetaMessage::TrackName(b"The Hinge"))),
        event(0, meta(MetaMessage::Tempo(750000.into()))),
        event(0, meta(MetaMessage::TimeSignature(4, 2, 24, 8))),
        event(0, meta(MetaMessage::Marker(b"I. Hold common tones"))),
        event(SPAN, meta(MetaMessage::Marker(b"II. Two swaps"))),
        event(SPAN, meta(MetaMessage::Marker(b"III. Retrace from D"))),
        event(SPAN, meta(MetaMessage::EndOfTrack)),
    ]);
    // The piano and mallets trade the first attack on each beat.
    let patterns = [
        [0, 68, 132, 225],
        [108, 0, 175, 60],
        [170, 88, 0, 46],
        [0, 166, 85, 0],
    ];
    let contour = [
        58, 50, 66, 60, 70, 61, 73, 58, 77, 63, 68, 55, 67, 49, 55, 47, 53,
    ];
    let mut expected = Vec::new();
    for (v, (name, program)) in [
        ("Piano bass", 0),
        ("Piano tenor", 0),
        ("Vibraphone low", 11),
        ("Vibraphone high", 11),
    ]
    .into_iter()
    .enumerate()
    {
        let midi = |message| TrackEventKind::Midi {
            channel: (v as u8).into(),
            message,
        };
        let mut seq = vec![
            (0, meta(MetaMessage::TrackName(name.as_bytes()))),
            (
                0,
                midi(MidiMessage::ProgramChange {
                    program: program.into(),
                }),
            ),
        ];
        let mut attacks = Vec::new();
        for (p, pass) in score.iter().enumerate() {
            let base = p as u32 * SPAN;
            for (j, chord) in pass.iter().enumerate() {
                let delay = if j == 16 {
                    [0, 48, 115, 210][v]
                } else {
                    patterns[j % 4][v]
                };
                let on = base + Q * j as u32 + delay;
                let off = if j == 16 {
                    base + SPAN - [100, 170, 270, 390][v]
                } else {
                    base + Q * (j as u32 + 1) - 20
                };
                let accent = if delay == 0 { 9 } else { 0 };
                let vel = contour[j] + accent - [0, 7, 9, 6][v];
                let key = chord[v].into();
                seq.push((
                    on,
                    midi(MidiMessage::NoteOn {
                        key,
                        vel: vel.into(),
                    }),
                ));
                seq.push((
                    off,
                    midi(MidiMessage::NoteOff {
                        key,
                        vel: 40.into(),
                    }),
                ));
                attacks.push((on, off, chord[v], vel));
            }
        }
        seq.push((END, meta(MetaMessage::EndOfTrack)));
        let mut last = 0;
        smf.tracks.push(
            seq.into_iter()
                .map(|(t, e)| {
                    let d = t - last;
                    last = t;
                    event(d, e)
                })
                .collect(),
        );
        expected.push(attacks);
    }
    let mut bytes = vec![];
    smf.write_std(&mut bytes).unwrap();
    let decoded = Smf::parse(&bytes).unwrap();
    assert_eq!(decoded.tracks.len(), 5);
    for (v, tr) in decoded.tracks[1..].iter().enumerate() {
        let (mut tick, mut live, mut n) = (0, None, 0);
        for e in tr {
            tick += e.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = e.kind {
                assert_eq!(channel.as_int() as usize, v);
                match message {
                    MidiMessage::NoteOn { key, vel } => assert!(
                        live.replace((tick, key.as_int(), vel.as_int())).is_none()
                            && vel.as_int() > 0
                    ),
                    MidiMessage::NoteOff { key, .. } => {
                        let (on, k, vel) = live.take().unwrap();
                        assert_eq!(k, key.as_int());
                        assert_eq!((on, tick, k, vel), expected[v][n]);
                        n += 1;
                    }
                    _ => (),
                }
            }
        }
        assert_eq!((tick, n, live), (END, 51, None));
    }
    std::fs::write("the-hinge.mid", bytes).unwrap();
    println!("The Hinge, 45 seconds, 204 verified attacks and releases");
}
