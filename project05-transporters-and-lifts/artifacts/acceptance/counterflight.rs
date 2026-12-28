//! Counterflight. Decode both string parts, then trade registers in contrary motion.
use midly::{
    Format, Header,
    MetaMessage::*,
    MidiMessage::*,
    Smf, Timing, TrackEvent,
    TrackEventKind::{Meta, Midi},
};
use std::{env, fs, path::Path};

const PULSE: u32 = 240;
const END: u32 = 72 * PULSE;
type Chord = [u8; 4];

fn decode(data: &[u8], first: usize, grid: impl Fn(u32) -> u32) -> Vec<Chord> {
    let score = Smf::parse(data).unwrap();
    assert_eq!(score.header.timing, Timing::Metrical(480.into()));
    let mut chords = vec![[0; 4]; 49];
    for (i, track) in score.tracks[first..first + 4].iter().enumerate() {
        let mut t = 0;
        let mut on = None;
        let mut count = 0;
        for event in track {
            t += event.delta.as_int();
            if let Midi { message, .. } = event.kind {
                match message {
                    NoteOn { key, vel } if vel.as_int() != 0 => {
                        assert!(on.replace((t, key.as_int())).is_none());
                        count += 1;
                    }
                    NoteOff { key, .. } | NoteOn { key, .. } => {
                        let (begin, note) = on.take().unwrap();
                        assert_eq!(note, key.as_int());
                        for (j, chord) in chords.iter_mut().enumerate() {
                            if (begin..t).contains(&grid(j as u32)) {
                                assert_eq!(chord[i], 0);
                                chord[i] = note;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(count, 13);
        assert!(on.is_none() && chords.iter().all(|q| q[i] != 0));
    }
    chords
}

fn main() {
    let root = env::args_os().nth(1).unwrap();
    let dir = Path::new(&root);
    let read = |file: &str| {
        decode(&fs::read(dir.join(file)).unwrap(), 1, |i| {
            if i == 0 { 0 } else { (5 + i) * PULSE }
        })
    };
    let up = read("Forty-Eight-Steps.reference.mid");
    let mut down = read("Forty-Eight-Steps.mid");
    down.reverse();
    assert_eq!((up[0], up[48]), ([48, 55, 62, 69], [60, 67, 74, 81]));
    assert_eq!((up[0], up[48]), (down[48], down[0]));
    assert_eq!([0, 12, 24, 36, 48].map(|i| up[i][0]), [48, 50, 55, 57, 60]);
    let mut nearest = i32::MAX;
    let mut closest = vec![];
    for j in 0..=48 {
        let sum = up[j]
            .iter()
            .chain(&down[j])
            .map(|&n| u16::from(n))
            .sum::<u16>();
        assert_eq!(sum, 516);
        let d = (0..4)
            .map(|i| (i32::from(up[j][i]) - i32::from(down[j][i])).abs())
            .sum();
        if d < nearest {
            nearest = d;
            closest.clear();
        }
        if d == nearest {
            closest.push(j);
        }
        assert_ne!(up[j], down[j]);
    }
    assert_eq!(nearest, 4);
    assert_eq!(closest, [24]);
    println!(
        "Nearest by total absolute semitones: {nearest} at {closest:?}. Centre: {:?} / {:?}",
        up[24], down[24]
    );
    let mut score = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let ev = |dt: u32, kind| TrackEvent {
        delta: dt.into(),
        kind,
    };
    score.tracks.push(vec![
        ev(0, Meta(TrackName(b"Counterflight"))),
        ev(0, Meta(TimeSignature(6, 3, 36, 8))),
        ev(0, Meta(Tempo(810000.into()))),
        ev(36 * PULSE, Meta(Tempo(750000.into()))),
        ev(24 * PULSE, Meta(Tempo(900000.into()))),
        ev(12 * PULSE, Meta(EndOfTrack)),
    ]);
    let names = [
        "Cello",
        "Viola",
        "Violin II",
        "Violin I",
        "Bassoon",
        "Clarinet",
        "Oboe",
        "Flute",
    ];
    let grid = |j: u32| if j == 0 { 0 } else { (11 + j) * PULSE };
    for (part, name) in names.iter().enumerate() {
        let (line, sign, pan) = if part < 4 {
            (&up, 1, 38u8)
        } else {
            (&down, -1, 90u8)
        };
        let midi = |delta, message| {
            ev(
                delta,
                Midi {
                    channel: (part as u8).into(),
                    message,
                },
            )
        };
        let mut track = vec![
            ev(0, Meta(TrackName(name.as_bytes()))),
            midi(
                0,
                ProgramChange {
                    program: [42u8, 41, 40, 40, 70, 71, 68, 73][part].into(),
                },
            ),
            midi(
                0,
                Controller {
                    controller: 10.into(),
                    value: pan.into(),
                },
            ),
        ];
        let i = part % 4;
        let mut last = 0;
        for j in 0..=48 {
            let note = line[j][i];
            if j > 0 && note == line[j - 1][i] {
                continue;
            }
            if j > 0 {
                assert_eq!(i32::from(note) - i32::from(line[j - 1][i]), sign);
            }
            let at = grid(j as u32);
            let next = (j + 1..=48).find(|&k| line[k][i] != note);
            let off = next
                .map(|k| grid(k as u32) - 12)
                .unwrap_or(END - 720 - (part as u32 % 4) * 110);
            let peak = 24 - j.abs_diff(24) as u8;
            let level = if j == 0 {
                if part < 4 { 52 } else { 41 }
            } else {
                45 + peak + if j % 3 == 1 { 7 } else { 0 } - if part >= 4 { 6 } else { 0 }
            };
            track.push(midi(
                at - last,
                NoteOn {
                    key: note.into(),
                    vel: level.into(),
                },
            ));
            track.push(midi(
                off - at,
                NoteOff {
                    key: note.into(),
                    vel: 0.into(),
                },
            ));
            last = off;
        }
        track.push(ev(END - last, Meta(EndOfTrack)));
        score.tracks.push(track);
    }
    let out = dir.join("Counterflight.mid");
    score.save(&out).unwrap();
    let bytes = fs::read(out).unwrap();
    assert_eq!(Smf::parse(&bytes).unwrap().tracks, score.tracks);
    assert_eq!(decode(&bytes, 1, grid), up);
    assert_eq!(decode(&bytes, 5, grid), down);
}
