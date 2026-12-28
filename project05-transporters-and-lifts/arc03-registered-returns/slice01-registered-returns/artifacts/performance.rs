//! Forty-Eight Steps. Score the selected ascent, never the archived quartet.
use midly::{
    Format, Header,
    MetaMessage::*,
    MidiMessage::*,
    Smf, Timing, TrackEvent as Event,
    TrackEventKind::{Meta, Midi},
};
use std::{fs, path::Path};
type Part = Vec<(u32, u32, u8, u8)>;
pub fn play(notes: &[[i32; 4]], out: &Path) {
    assert_eq!(notes.len(), 49);
    let tick = 240;
    let end = 60 * tick;
    let mut parts: Vec<Part> = vec![vec![]; 5];
    let mut starts = [0; 4];
    let mut levels = [48u8, 46, 44, 42];
    let mut order = String::new();
    for (j, pair) in notes.windows(2).enumerate() {
        let changed = (0..4)
            .filter(|&i| pair[0][i] != pair[1][i])
            .collect::<Vec<_>>();
        assert_eq!(changed.len(), 1);
        let i = changed[0];
        assert_eq!(pair[1][i] - pair[0][i], 1);
        let on = (6 + j as u32) * tick;
        if j > 0 && j % 6 == 0 {
            order.push(' ');
        }
        order.push(char::from(b'1' + i as u8));
        let swell = [0, 5, 11, 16, 9, 14, 19, 3][j / 6];
        parts[i].push((
            starts[i],
            on - 8,
            u8::try_from(pair[0][i]).unwrap(),
            levels[i],
        ));
        starts[i] = on;
        levels[i] = 42 + swell;
        // The harp articulates the one moving voice, doubled an octave above.
        let accent = [12, 1, 3, 9, 0, 4][j % 6];
        let off = if j == 47 {
            end - 180
        } else {
            on + if j % 3 == 0 { 218 } else { 161 }
        };
        parts[4].push((
            on,
            off,
            u8::try_from(pair[1][i] + 12).unwrap(),
            51 + swell + accent,
        ));
    }
    println!("Moving voices {order}");
    for i in 0..4 {
        parts[i].push((
            starts[i],
            end - 100,
            u8::try_from(notes[48][i]).unwrap(),
            levels[i],
        ));
        assert_eq!(parts[i].len(), 13);
    }
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let ev = |delta: u32, kind| Event {
        delta: delta.into(),
        kind,
    };
    smf.tracks.push(vec![
        ev(0, Meta(TrackName(b"Forty-Eight Steps"))),
        ev(0, Meta(TimeSignature(6, 3, 36, 8))),
        ev(0, Meta(Tempo(650000.into()))),
        ev(end, Meta(EndOfTrack)),
    ]);
    let names = ["Cello", "Viola", "Violin II", "Violin I", "Harp"];
    let programs = [42u8, 41, 40, 40, 46];
    for (i, part) in parts.iter().enumerate() {
        let event = |d, message| {
            ev(
                d,
                Midi {
                    channel: (i as u8).into(),
                    message,
                },
            )
        };
        let mut track = vec![
            ev(0, Meta(TrackName(names[i].as_bytes()))),
            event(
                0,
                ProgramChange {
                    program: programs[i].into(),
                },
            ),
        ];
        let mut at = 0;
        for &(on, off, key, level) in part {
            assert!(on >= at && off > on && key <= 127);
            track.push(event(
                on - at,
                NoteOn {
                    key: key.into(),
                    vel: level.into(),
                },
            ));
            track.push(event(
                off - on,
                NoteOff {
                    key: key.into(),
                    vel: 0.into(),
                },
            ));
            at = off;
        }
        track.push(ev(end - at, Meta(EndOfTrack)));
        smf.tracks.push(track);
    }
    smf.save(out).unwrap();
    let data = fs::read(out).unwrap();
    let saved = Smf::parse(&data).unwrap();
    assert_eq!(saved.header, smf.header);
    assert_eq!(saved.tracks, smf.tracks);
    // Independently decode sounding string pitches at every arrival.
    for (i, track) in saved.tracks[1..5].iter().enumerate() {
        let mut at = 0;
        let mut attacks = vec![];
        for e in track {
            at += e.delta.as_int();
            if let Midi {
                message: NoteOn { key, .. },
                ..
            } = e.kind
            {
                attacks.push((at, key.as_int()));
            }
        }
        for (j, q) in notes.iter().enumerate() {
            let at = if j == 0 { 0 } else { (j as u32 + 5) * tick };
            let key = attacks
                .iter()
                .rev()
                .find(|(time, _)| *time <= at)
                .unwrap()
                .1;
            assert_eq!(i32::from(key), q[i]);
        }
    }
    println!("Checked 49 sonorities, 52 bowed attacks, 48 harp attacks, 19.5 seconds");
}
