//! One Floor Higher. A two-player performance of the triangle.
use midly::{
    Format, Header,
    MetaMessage::*,
    MidiMessage::*,
    Smf, Timing, TrackEvent as Event,
    TrackEventKind::{Meta, Midi},
};
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{Connection, IntegerConnection},
};
use std::{fs, path::PathBuf};
pub fn play(path: PathBuf) {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (2, 0)]).unwrap();
    let proj = Projection::new(3, vec![0, 1, 2, 0, 1, 2]).unwrap();
    let swap = Permutation::new(vec![1, 0]).unwrap();
    let conn = Connection::new(
        &graph,
        &proj,
        graph.arcs().map(|(x, y)| {
            (
                x,
                y,
                if x + y == 2 {
                    swap.clone()
                } else {
                    Permutation::identity(2)
                },
            )
        }),
    )
    .unwrap();
    let lift = IntegerConnection::new(
        &conn,
        graph.arcs().map(|(x, y)| {
            (
                x,
                y,
                match (x, y) {
                    (2, 0) => vec![0, 1],
                    (0, 2) => vec![-1, 0],
                    _ => vec![0, 0],
                },
            )
        }),
    )
    .unwrap();
    // Forward and back, then twice forward. A held question at the join.
    let route = [1, 2, 0, 2, 1, 0, 1, 2, 0, 1, 2, 0];
    let attacks = [0, 6, 9, 12, 18, 21, 24, 30, 33, 36, 42, 45, 48];
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let event = |d: u32, kind| Event {
        delta: d.into(),
        kind,
    };
    smf.tracks.push(vec![
        event(0, Meta(TrackName(b"One Floor Higher"))),
        event(0, Meta(TimeSignature(6, 3, 36, 8))),
        event(0, Meta(Tempo(600_000.into()))),
        event(60 * 240, Meta(EndOfTrack)),
    ]);
    let mut expected = vec![];
    for (part, (name, program, velocity)) in [("Bassoon", 70, 76u8), ("Clarinet", 71, 67)]
        .into_iter()
        .enumerate()
    {
        let trace = lift.trace((part * 3, 0), &route).unwrap();
        let pitches: Vec<_> = trace
            .iter()
            .map(|&(id, k)| u8::try_from([48, 50, 53, 55, 57, 59][id] + 12 * k).unwrap())
            .collect();
        assert_eq!(
            &pitches[..7],
            if part == 0 {
                &[48, 50, 53, 55, 53, 50, 48]
            } else {
                &[55, 57, 59, 60, 59, 57, 55]
            }
        );
        assert_eq!(
            &pitches[6..],
            if part == 0 {
                &[48, 50, 53, 55, 57, 59, 60]
            } else {
                &[55, 57, 59, 60, 62, 65, 67]
            }
        );
        let note = |d, msg| {
            event(
                d,
                Midi {
                    channel: (part as u8).into(),
                    message: msg,
                },
            )
        };
        let mut track = vec![
            event(0, Meta(TrackName(name.as_bytes()))),
            note(
                0,
                ProgramChange {
                    program: program.into(),
                },
            ),
        ];
        // The answering player waits an eighth, then catches the leader.
        let starts: Vec<_> = attacks
            .iter()
            .enumerate()
            .map(|(i, &beat)| {
                240 * (beat
                    + match (part, i) {
                        (1, 0..=2) | (0, 3..=5) | (1, 7..=8) | (0, 10..=11) => 1,
                        _ => 0,
                    })
            })
            .collect();
        let mut last = 0;
        let mut events = vec![];
        for (i, &key) in pitches.iter().enumerate() {
            let on = starts[i];
            let off = starts.get(i + 1).copied().unwrap_or(60 * 240)
                - match i {
                    5 | 8 => 135,
                    6 => 260,
                    12 => 360,
                    _ => 28,
                };
            let level =
                (i32::from(velocity) + [0, 3, 6, 9, 2, -5, -10, -4, 0, 4, 8, 10, -1][i]) as u8;
            track.push(note(
                on - last,
                NoteOn {
                    key: key.into(),
                    vel: level.into(),
                },
            ));
            track.push(note(
                off - on,
                NoteOff {
                    key: key.into(),
                    vel: 0.into(),
                },
            ));
            events.extend([(on, key, true), (off, key, false)]);
            last = off;
        }
        track.push(event(60 * 240 - last, Meta(EndOfTrack)));
        smf.tracks.push(track);
        expected.push(events);
    }
    smf.save(&path).unwrap();
    let bytes = fs::read(&path).unwrap();
    let check = Smf::parse(&bytes).unwrap();
    assert_eq!(check.header, smf.header);
    assert_eq!(check.tracks.len(), 3);
    for (part, track) in check.tracks.iter().skip(1).enumerate() {
        let mut at = 0;
        let mut actual = vec![];
        for ev in track {
            at += ev.delta.as_int();
            if let Midi { channel, message } = ev.kind {
                assert_eq!(channel.as_int() as usize, part);
                match message {
                    NoteOn { key, vel } => {
                        assert!(vel.as_int() > 0);
                        actual.push((at, key.as_int(), true))
                    }
                    NoteOff { key, .. } => actual.push((at, key.as_int(), false)),
                    ProgramChange { program } => assert_eq!(program.as_int() as usize, 70 + part),
                    _ => panic!(),
                }
            }
        }
        assert_eq!(at, 60 * 240);
        assert_eq!(actual, expected[part]);
    }
    println!("One Floor Higher, 26 attacks and releases, 10 bars, 18 seconds");
}
