//! Build a six-part listening study from the external client's verified transcript.
//! Use the locked midly dependency from artifacts/four-returns/check.
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use std::{env, fs};
type Note = (u32, u32, u8, u8);
fn numbers(s: &str) -> Vec<u8> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect()
}
fn main() {
    let [text, file]: [String; 2] = env::args().skip(1).collect::<Vec<_>>().try_into().unwrap();
    let report = fs::read_to_string(text).unwrap();
    assert_eq!(report.lines().last(), Some("PASS"));
    let route = numbers(
        report
            .lines()
            .find_map(|s| s.strip_prefix("One route: "))
            .unwrap(),
    );
    let phrases: Vec<_> = report
        .lines()
        .filter_map(|s| s.split_once(", voices ").map(|(_, s)| numbers(s)))
        .collect();
    assert_eq!(route, [2, 9, 3, 9, 4, 9, 5, 9, 5, 10, 5, 11, 6, 11]);
    assert_eq!(phrases.len(), 3);
    let mut parts: [Vec<Note>; 6] = Default::default();
    // Concert pitch. Each part has its own rests, including a breath before each repeat.
    let mut add =
        |p: usize, b: u32, d: u32, key: u8, v: u8| parts[p].push((b * 480, b * 480 + d, key, v));
    for (i, [lo, hi]) in [[60, 67], [64, 71], [62, 69], [60, 67], [62, 69], [64, 71]]
        .into_iter()
        .enumerate()
    {
        let b = i as u32 * 4;
        let v = [60, 65, 52, 58, 69, 57][i];
        add(4, b, 1440, lo, v);
        add(5, b, 1440, hi, v - 6);
    }
    for half in [24, 32] {
        add(0, half, 3710, 48, 54);
        add(1, half, 3710, 55, 49);
    }
    for (i, pair) in route.chunks_exact(2).enumerate() {
        let b = 24 + 2 * i as u32;
        let len = if i == 6 { 1680 } else { 945 };
        let v = [56, 59, 64, 68, 77, 65, 54][i];
        add(2, b, len, 60 + pair[0], v);
        add(3, b, len, 60 + pair[1], v - 6);
    }
    for (i, line) in phrases.iter().enumerate() {
        assert_eq!(line.len(), 16);
        let sum: u32 = (4..16)
            .map(|j| u32::from(line[j].abs_diff(line[j - 4])))
            .sum();
        assert_eq!(sum, [34, 35, 35][i]);
        for (n, chord) in line.chunks_exact(4).enumerate() {
            assert_eq!(chord[3], [62, 69, 64, 71][n]);
            for (part, &key) in chord.iter().enumerate() {
                add(
                    [0, 1, 2, 5][part],
                    40 + 8 * i as u32 + 2 * n as u32,
                    [914, 900, 875, 720][n],
                    key,
                    [54, 62, 56, 50][n] + [4, 1, 2, 8][part],
                );
            }
        }
    }
    for (n, chord) in [[48, 55, 62, 69], [50, 57, 64, 71]].into_iter().enumerate() {
        for (p, note) in chord.into_iter().enumerate() {
            add(
                [0, 1, 4, 5][p],
                64 + 4 * n as u32,
                1710,
                note,
                49 - 4 * n as u8,
            );
        }
    }
    let end = 72 * 480;
    let mut score = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let mut conductor = vec![TrackEvent {
        delta: 0.into(),
        kind: TrackEventKind::Meta(MetaMessage::Tempo(750000.into())),
    }];
    let mut last = 0;
    for (b, label) in [
        (0, "Between the fifths"),
        (12, "Put D-A between"),
        (24, "Hold C-G"),
        (32, "F-Bb"),
        (40, "34"),
        (48, "35a"),
        (56, "35b"),
        (64, "Two parents"),
    ] {
        conductor.push(TrackEvent {
            delta: (b * 480u32 - last).into(),
            kind: TrackEventKind::Meta(MetaMessage::Marker(label.as_bytes())),
        });
        last = b * 480;
    }
    conductor.push(TrackEvent {
        delta: (end - last).into(),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    score.tracks.push(conductor);
    for (p, (instrument, program)) in [
        ("Bassoon", 70u8),
        ("Clarinet I", 71),
        ("Oboe", 68),
        ("Clarinet II", 71),
        ("English horn", 69),
        ("Flute", 73),
    ]
    .into_iter()
    .enumerate()
    {
        let midi = |message| TrackEventKind::Midi {
            channel: (p as u8).into(),
            message,
        };
        let mut tr = vec![
            TrackEvent {
                delta: 0.into(),
                kind: TrackEventKind::Meta(MetaMessage::TrackName(instrument.as_bytes())),
            },
            TrackEvent {
                delta: 0.into(),
                kind: midi(MidiMessage::ProgramChange {
                    program: program.into(),
                }),
            },
        ];
        let mut t = 0;
        for &(start, stop, key, v) in &parts[p] {
            assert!(start >= t && start < stop && stop <= end);
            tr.push(TrackEvent {
                delta: (start - t).into(),
                kind: midi(MidiMessage::NoteOn {
                    key: key.into(),
                    vel: v.into(),
                }),
            });
            tr.push(TrackEvent {
                delta: (stop - start).into(),
                kind: midi(MidiMessage::NoteOff {
                    key: key.into(),
                    vel: 0.into(),
                }),
            });
            t = stop;
        }
        tr.push(TrackEvent {
            delta: (end - t).into(),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        });
        score.tracks.push(tr);
    }
    let mut bytes = vec![];
    score.write_std(&mut bytes).unwrap();
    let parsed = Smf::parse(&bytes).unwrap();
    assert_eq!(parsed.tracks.len(), 7);
    for (p, tr) in parsed.tracks.iter().skip(1).enumerate() {
        let mut played = vec![];
        let mut active = None;
        let mut now = 0;
        for e in tr {
            now += e.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = e.kind {
                assert_eq!(channel.as_int() as usize, p);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert!(active.replace((now, key.as_int(), vel.as_int())).is_none())
                    }
                    MidiMessage::NoteOff { key, .. } => {
                        let (start, k, v) = active.take().unwrap();
                        assert_eq!(k, key.as_int());
                        played.push((start, now, k, v));
                    }
                    MidiMessage::ProgramChange { .. } => {}
                    _ => panic!("unplanned MIDI"),
                }
            }
        }
        assert!(active.is_none());
        assert_eq!(now, end);
        assert_eq!(parts[p], played);
    }
    fs::write(file, bytes).unwrap();
    println!(
        "{} verified attacks over 72 beats",
        parts.iter().map(Vec::len).sum::<usize>()
    );
}
