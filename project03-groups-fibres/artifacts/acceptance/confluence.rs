//! Confluence. The two quartets follow opposite directions on the first
//! base lap of Four Returns. Run with the packaged example folder as argv1.
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};
use music_comp_mt::quintal::{PcChord, VoicedChord, is_adjacent};
use std::{env, fs, path::PathBuf};
type Chord = [u8; 4];
fn set(v: Chord) -> PcChord {
    VoicedChord::new(v).unwrap().to_pc_chord().unwrap()
}
fn step(v: Chord, k: i64) -> Chord {
    let pcs = CyclicSet::new(12, set(v).pcs().map(u32::from)).unwrap();
    let s = PeriodicScale::new(&pcs, v[0].into()).unwrap();
    v.map(|p| s.shift(p.into(), k).unwrap().coordinate.try_into().unwrap())
}
fn follow(start: Chord, lap: &[PcChord], up: bool) -> Vec<Chord> {
    let mut out = vec![start];
    for i in 1..=24 {
        let v = *out.last().unwrap();
        let target = lap[if up { i % 12 } else { (24 - i) % 12 }];
        assert!(is_adjacent(&set(v), &target));
        let candidates: Vec<_> = (0..4)
            .filter_map(|j| {
                let mut next = v;
                next[j] = next[j].checked_add_signed(if up { 1 } else { -1 })?;
                (VoicedChord::new(next).ok()?.to_pc_chord().ok()? == target).then_some(next)
            })
            .collect();
        assert_eq!(candidates.len(), 1);
        out.push(candidates[0]);
        if i % 12 == 0 {
            assert_eq!(
                out[i],
                step(start, (if up { 1 } else { -1 }) * (i / 12) as i64)
            );
        }
    }
    out
}
const Q: u32 = 480;
const END: u32 = 68 * Q;
fn time(i: usize) -> u32 {
    let beats = [0, 4, 7, 9, 12, 17, 24, 32, 35, 38, 42, 46, 52];
    if i == 0 {
        0
    } else {
        (64 * ((i - 1) / 12) as u32 + beats[1 + (i - 1) % 12]) * 120
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Note {
    on: u32,
    off: u32,
    key: u8,
    vel: u8,
}
fn phrase(voice: usize, seq: &[Chord], offset: u32, joined: bool) -> Vec<Note> {
    let contour = [55, 64, 66, 62, 70, 75, 78, 62, 65, 67, 62, 54, 51];
    let j = voice % 4;
    let mut notes = Vec::<Note>::new();
    for (i, chord) in seq.iter().enumerate() {
        if i != 0 && chord[j] == seq[i - 1][j] {
            continue;
        }
        let on = offset + time(i);
        if let Some(last) = notes.last_mut() {
            last.off = on;
        }
        let vel = contour[if i == 0 { 0 } else { 1 + (i - 1) % 12 }]
            + [5, 0, 2, 6, 4, 1, 0, 2][voice]
            - if joined { 10 } else { 0 };
        // Release the outer voices in pairs, leaving the shared D4 exposed.
        let off = if !joined {
            offset + 15 * Q + 120
        } else {
            END - [1440, 1100, 720, 0, 0, 780, 1170, 1520][voice]
        };
        notes.push(Note {
            on,
            off,
            key: chord[j],
            vel,
        });
    }
    notes
}
fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
    TrackEvent {
        delta: delta.into(),
        kind,
    }
}
fn main() {
    let dir = PathBuf::from(env::args_os().nth(1).expect("example directory"));
    let text = fs::read_to_string(dir.join("walk.txt")).unwrap();
    let original: Vec<Chord> = text
        .lines()
        .skip(1)
        .map(|l| {
            let row = l.split_once('[').unwrap().1.split_once(']').unwrap().0;
            row.split(", ")
                .map(|p| p.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(original.len(), 49);
    let lap: Vec<_> = original[..12].iter().copied().map(set).collect();
    let upper = music_comp_mt::quartal::quartal_root(&lap[0], 4)
        .unwrap()
        .into_voiced()
        .pitches();
    assert_eq!(upper, [69, 74, 79, 84]);
    let strings = follow(original[0].map(|x| x - 12), &lap, true);
    let winds = follow(upper, &lap, false);
    for i in 0..=24 {
        assert_eq!(strings[i], original[i].map(|x| x - 12));
        assert_eq!(set(strings[i]) == set(winds[i]), i % 6 == 0);
        assert_eq!(strings[i][3].cmp(&winds[i][0]), i.cmp(&24));
        if strings[i][3] == winds[i][0] {
            println!("Shared D at step {i}, tick {}", 32 * Q + time(i));
        }
        if i % 6 == 0 {
            println!("step {i} strings {:?} winds {:?}", strings[i], winds[i]);
        }
    }
    assert_eq!((strings[24][3], winds[24][0]), (62, 62));
    let meta = TrackEventKind::Meta;
    let mut file = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let mut markers = vec![
        event(0, meta(MetaMessage::TrackName(b"Confluence"))),
        event(0, meta(MetaMessage::Tempo(750000.into()))),
        event(0, meta(MetaMessage::TimeSignature(4, 2, 24, 8))),
    ];
    for (i, title) in [
        "I. Strings ascend",
        "II. Winds descend",
        "III. Together",
        "IV. Into D",
    ]
    .iter()
    .enumerate()
    {
        markers.push(event(
            if i == 0 { 0 } else { 16 * Q },
            meta(MetaMessage::Marker(title.as_bytes())),
        ));
    }
    markers.push(event(20 * Q, meta(MetaMessage::EndOfTrack)));
    file.tracks.push(markers);
    let parts = [
        ("Cello", 42),
        ("Viola", 41),
        ("Violin II", 40),
        ("Violin I", 40),
        ("Bassoon", 70),
        ("Clarinet", 71),
        ("Oboe", 68),
        ("Flute", 73),
    ];
    let mut expected = Vec::new();
    for (v, (name, program)) in parts.into_iter().enumerate() {
        let seq = if v < 4 { &strings } else { &winds };
        let mut notes = phrase(v, &seq[..13], if v < 4 { 0 } else { 16 * Q }, false);
        notes.extend(phrase(v, seq, 32 * Q, true));
        let midi = |message| TrackEventKind::Midi {
            channel: (v as u8).into(),
            message,
        };
        let mut tr = vec![
            event(0, meta(MetaMessage::TrackName(name.as_bytes()))),
            event(
                0,
                midi(MidiMessage::ProgramChange {
                    program: program.into(),
                }),
            ),
            event(
                0,
                midi(MidiMessage::Controller {
                    controller: 10.into(),
                    value: [28, 38, 47, 55, 72, 81, 90, 100][v].into(),
                }),
            ),
        ];
        let mut tick = 0;
        for n in &notes {
            assert!(tick <= n.on && n.on < n.off);
            tr.push(event(
                n.on - tick,
                midi(MidiMessage::NoteOn {
                    key: n.key.into(),
                    vel: n.vel.into(),
                }),
            ));
            tr.push(event(
                n.off - n.on,
                midi(MidiMessage::NoteOff {
                    key: n.key.into(),
                    vel: 36.into(),
                }),
            ));
            tick = n.off;
        }
        tr.push(event(END - tick, meta(MetaMessage::EndOfTrack)));
        file.tracks.push(tr);
        expected.push(notes);
    }
    let mut bytes = Vec::new();
    file.write_std(&mut bytes).unwrap();
    let read = Smf::parse(&bytes).unwrap();
    assert_eq!(read.tracks.len(), 9);
    let mut count = 0;
    for (v, tr) in read.tracks[1..].iter().enumerate() {
        let (mut tick, mut live, mut heard) = (0, None, vec![]);
        for e in tr {
            tick += e.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = e.kind {
                assert_eq!(channel.as_int() as usize, v);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert!(
                            vel.as_int() > 0
                                && live.replace((tick, key.as_int(), vel.as_int())).is_none()
                        );
                    }
                    MidiMessage::NoteOff { key, .. } => {
                        let (on, k, vel) = live.take().unwrap();
                        assert_eq!(k, key.as_int());
                        heard.push(Note {
                            on,
                            off: tick,
                            key: k,
                            vel,
                        });
                    }
                    _ => (),
                }
            }
        }
        assert_eq!((tick, live), (END, None));
        assert_eq!(heard, expected[v]);
        for i in 0..=24 {
            let t = 32 * Q + time(i);
            let playing: Vec<_> = heard
                .iter()
                .filter(|n| n.on <= t && t < n.off)
                .map(|n| n.key)
                .collect();
            assert_eq!(
                playing,
                [if v < 4 {
                    strings[i][v]
                } else {
                    winds[i][v - 4]
                }]
            );
        }
        count += heard.len();
    }
    assert_eq!(count, 88);
    fs::write("confluence.mid", bytes).unwrap();
    println!("{count} attacks and releases, 51 seconds, 8 parts");
}
