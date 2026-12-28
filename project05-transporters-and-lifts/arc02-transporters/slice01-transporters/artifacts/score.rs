//! Eight Ways Across for two antiphonal cello and viola pairs.
use midly::{
    Format, Header,
    MetaMessage::*,
    MidiMessage::*,
    Smf, Timing, TrackEvent as Event,
    TrackEventKind::{Meta, Midi},
};
use std::{collections::BTreeSet, fs, path::Path};
type Row = [usize; 4];

pub fn play(answers: &[Row], ending: Row, out: &Path) {
    // Walk a Gray code on the three choices: which dyad leads, and which
    // member of each dyad enters first. One decision changes per variation.
    let mut bars = vec![[0, 1, 2, 3]];
    for i in 0..8 {
        let bits = i ^ (i >> 1);
        let mut a = [0, 2];
        let mut b = [1, 3];
        if bits & 1 != 0 {
            a.reverse();
        }
        if bits & 2 != 0 {
            b.reverse();
        }
        if bits & 4 != 0 {
            std::mem::swap(&mut a, &mut b);
        }
        let row = [a[0], a[1], b[0], b[1]];
        bars.push(*answers.iter().find(|&&r| r == row).unwrap());
    }
    assert_eq!(
        bars[1..].iter().collect::<BTreeSet<_>>(),
        answers.iter().collect()
    );
    bars.push(ending);
    println!("Score order {bars:?}");
    let pitches = [48u8, 55, 62, 69];
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let ev = |delta: u32, kind| Event {
        delta: delta.into(),
        kind,
    };
    const BAR: u32 = 1440;
    let stop = 11 * BAR;
    smf.tracks.push(vec![
        ev(0, Meta(TrackName(b"Eight Ways Across"))),
        ev(0, Meta(TimeSignature(6, 3, 36, 8))),
        ev(0, Meta(Tempo(720000.into()))),
        ev(stop, Meta(EndOfTrack)),
    ]);
    let mut expected = vec![];
    for (part, (name, program)) in [
        ("Cello I", 42),
        ("Viola I", 41),
        ("Cello II", 42),
        ("Viola II", 41),
    ]
    .into_iter()
    .enumerate()
    {
        let note = |t, msg| {
            ev(
                t,
                Midi {
                    channel: (part as u8).into(),
                    message: msg,
                },
            )
        };
        let mut track = vec![
            ev(0, Meta(TrackName(name.as_bytes()))),
            note(
                0,
                ProgramChange {
                    program: program.into(),
                },
            ),
        ];
        let mut last = 0;
        let mut events = vec![];
        for (bar, row) in bars.iter().enumerate() {
            let tick = bar as u32 * BAR;
            let offset = match bar {
                3 | 4 | 7 | 8 => [0, 360, 720, 1080],
                _ => [0, 240, 720, 960],
            };
            let on = tick + offset[part];
            let key = pitches[row[part]];
            let velocity = [60u8, 52, 57, 63, 69, 76, 73, 67, 58, 50][bar] + [4, 0, 6, 1][part];
            // Open out the dry antiphonal pairs into a four-note resonance.
            let off = match (bar, part) {
                (9, _) => stop - 110,
                (0 | 4 | 5 | 8, _) => tick + BAR - 60,
                (_, 0 | 1) => tick + 675,
                _ => tick + BAR - 80,
            };
            assert!(on >= last && off > on);
            track.push(note(
                on - last,
                NoteOn {
                    key: key.into(),
                    vel: velocity.into(),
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
        track.push(ev(stop - last, Meta(EndOfTrack)));
        smf.tracks.push(track);
        expected.push(events);
    }
    smf.save(out).unwrap();
    let bytes = fs::read(out).unwrap();
    let check = Smf::parse(&bytes).unwrap();
    assert_eq!(check.header, smf.header);
    assert_eq!(check.tracks.len(), 5);
    for (part, track) in check.tracks.iter().skip(1).enumerate() {
        let mut at = 0;
        let mut events = vec![];
        for event in track {
            at += event.delta.as_int();
            if let Midi { channel, message } = event.kind {
                assert_eq!(channel.as_int() as usize, part);
                match message {
                    NoteOn { key, vel } => {
                        assert!(vel.as_int() > 0);
                        events.push((at, key.as_int(), true));
                    }
                    NoteOff { key, .. } => events.push((at, key.as_int(), false)),
                    ProgramChange { program } => {
                        assert_eq!(program.as_int(), [42, 41, 42, 41][part])
                    }
                    _ => panic!(),
                }
            }
        }
        assert_eq!(at, stop);
        assert_eq!(events, expected[part]);
    }
    println!("Matched 40 attacks and releases, 11 bars in 6/8, 23.76 seconds");
}
