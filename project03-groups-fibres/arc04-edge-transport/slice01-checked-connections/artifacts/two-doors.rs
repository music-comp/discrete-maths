//! Two Doors · concert pitch string quartet. Read the four "phrase" rows
//! produced by the actual catalogue client, in their printed order.
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use std::{env, fs};
type Chord = [u8; 4];
const HALF: u32 = 960;
const PHRASE: u32 = 8 * HALF;
const END: u32 = 4 * PHRASE;
fn cost(a: Chord, b: Chord) -> u16 {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| u16::from(x.abs_diff(y)))
        .sum()
}
fn nearest(previous: Chord, current: Chord) -> Chord {
    // All MIDI-representable common octave lifts. On a tie take the lower.
    (-10..=10)
        .filter_map(|oct: i16| {
            let shifted = current.map(|v| i16::from(v) + 12 * oct);
            shifted
                .iter()
                .all(|v| (0..=127).contains(v))
                .then(|| shifted.map(|v| v as u8))
        })
        .min_by_key(|&v| cost(previous, v))
        .unwrap()
}
fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
    TrackEvent {
        delta: delta.into(),
        kind,
    }
}
fn main() {
    let log = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let input: Vec<Vec<Chord>> = log
        .lines()
        .filter_map(|s| s.strip_prefix("phrase "))
        .map(|text| {
            let a: Vec<u8> = text
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(a.len(), 28);
            a.as_chunks::<4>().0.to_vec()
        })
        .collect();
    assert_eq!(input.len(), 4);
    let mut music = Vec::new();
    for idx in [0, 2, 1, 3] {
        let mut phrase = vec![input[idx][0]];
        for &row in &input[idx][1..] {
            let v = nearest(*phrase.last().unwrap(), row);
            if idx % 2 == 0 {
                assert_eq!(v, row);
            }
            phrase.push(v);
        }
        let costs: Vec<_> = phrase.windows(2).map(|w| cost(w[0], w[1])).collect();
        println!("{phrase:?}  motion {costs:?}");
        if idx == 1 {
            assert_eq!(costs, [1, 1, 1, 1, 1, 11]);
        } else {
            assert_eq!(costs, [1; 6]);
        }
        music.push(phrase);
    }
    assert_eq!(music[0][..6], music[2][..6]);
    assert_eq!(music[1], music[3]);
    assert_eq!(music[0][6], [48, 56, 65, 71]);
    assert_eq!(music[1][6], [47, 53, 60, 68]);
    assert_eq!(music[1][6], music[2][6]);
    let mut score = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let meta = |x| TrackEventKind::Meta(x);
    let mut guide = vec![
        event(0, meta(MetaMessage::TrackName(b"Two Doors"))),
        event(0, meta(MetaMessage::Tempo(750000.into()))),
        event(0, meta(MetaMessage::TimeSignature(4, 2, 24, 8))),
    ];
    let cues: [&[u8]; 4] = [
        b"I. Up / common tones",
        b"II. Down / common tones",
        b"III. Up / keep the index",
        b"IV. Down / keep the index",
    ];
    for (i, cue) in cues.into_iter().enumerate() {
        guide.push(event(
            if i == 0 { 0 } else { PHRASE },
            meta(MetaMessage::Marker(cue)),
        ));
    }
    guide.push(event(PHRASE, meta(MetaMessage::EndOfTrack)));
    score.tracks.push(guide);
    // Tie each stationary part across changes. Bow pressure swells in contrary
    // pairs, with an accent for a moving player and an unhurried release.
    for (v, (name, patch)) in [
        ("Cello", 42),
        ("Viola", 41),
        ("Violin II", 40),
        ("Violin I", 40),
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
                    program: patch.into(),
                }),
            ),
        ];
        for (p, phrase) in music.iter().enumerate() {
            let start = p as u32 * PHRASE;
            for tick in (0..PHRASE).step_by(120) {
                let wave = [63, 73, 81, 87, 92, 99, 90, 71, 46];
                let k = (tick / HALF) as usize;
                let l = (tick % HALF) as i32;
                let value = wave[k]
                    + (wave[k + 1] - wave[k]) * l / (HALF as i32)
                    + if v % 2 == k % 2 { 3 } else { -3 };
                seq.push((
                    start + tick,
                    midi(MidiMessage::Controller {
                        controller: 11.into(),
                        value: (value as u8).into(),
                    }),
                ));
            }
            for (i, row) in phrase.iter().enumerate() {
                if i > 0 && phrase[i - 1][v] == row[v] {
                    continue;
                }
                let next = (i + 1..7).find(|&k| phrase[k][v] != row[v]);
                let on = start + i as u32 * HALF;
                let off =
                    start + next.map_or(PHRASE - [150, 200, 255, 320][v], |k| k as u32 * HALF - 24);
                let key = row[v].into();
                let vel = [57, 65, 72, 66, 74, 70, 63][i] - [0, 2, 3, 5][v];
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
                        vel: 46.into(),
                    }),
                ));
            }
        }
        seq.push((END, meta(MetaMessage::EndOfTrack)));
        seq.sort_by_key(|&(t, _)| t);
        let mut last = 0;
        score.tracks.push(
            seq.into_iter()
                .map(|(tick, msg)| {
                    let delta = tick - last;
                    last = tick;
                    event(delta, msg)
                })
                .collect(),
        );
    }
    // Decode the bytes. Verify the actual voice sounding inside each chord,
    // four silent breaths, monophony and the full duration of every part.
    let mut bytes = vec![];
    score.write_std(&mut bytes).unwrap();
    let smf = Smf::parse(&bytes).unwrap();
    assert_eq!(smf.tracks.len(), 5);
    let mut count = 0;
    for (v, tr) in smf.tracks[1..].iter().enumerate() {
        let (mut t, mut sounding) = (0, None);
        let mut slots = Vec::new();
        for e in tr {
            t += e.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = e.kind {
                assert_eq!(channel.as_int() as usize, v);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert!(vel.as_int() > 0 && sounding.replace((t, key)).is_none());
                        count += 1;
                    }
                    MidiMessage::NoteOff { key, .. } => {
                        let (on, k) = sounding.take().unwrap();
                        assert_eq!(k, key);
                        slots.push((on, t, key.as_int()));
                    }
                    _ => (),
                }
            }
        }
        assert_eq!((t, sounding), (END, None));
        let at = |time| {
            slots
                .iter()
                .find(|&&(on, off, _)| on <= time && time < off)
                .map(|s| s.2)
        };
        for (p, phrase) in music.iter().enumerate() {
            let base = p as u32 * PHRASE;
            for (i, row) in phrase.iter().enumerate() {
                assert_eq!(at(base + i as u32 * HALF + 480), Some(row[v]));
            }
            assert_eq!(at(base + PHRASE - 1), None);
        }
    }
    assert_eq!(count, 43);
    fs::write("two-doors.mid", bytes).unwrap();
    println!("Two Doors · 48 seconds · 43 attacks · 112 checked voice positions");
}
