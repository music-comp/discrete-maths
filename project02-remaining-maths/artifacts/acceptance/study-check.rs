//! Independent read-only decoding of the new six-part study.
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use std::{collections::BTreeMap, env, fs};
fn main() {
    let file = env::args().nth(1).expect("MIDI path");
    let bytes = fs::read(file).unwrap();
    let score = Smf::parse(&bytes).unwrap();
    assert_eq!(score.tracks.len(), 7);
    assert_eq!(score.header.timing, Timing::Metrical(480.into()));
    let mut notes = Vec::new();
    let mut markers = Vec::new();
    for (track, tr) in score.tracks.iter().enumerate() {
        let mut tick = 0;
        let mut active = BTreeMap::new();
        for e in tr {
            tick += e.delta.as_int();
            match e.kind {
                TrackEventKind::Midi { channel, message } => {
                    assert_eq!(usize::from(channel.as_int()) + 1, track);
                    match message {
                        MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                            assert!(active.insert(key.as_int(), tick).is_none());
                        }
                        MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. } => {
                            let start = active.remove(&key.as_int()).unwrap();
                            assert!(start < tick);
                            notes.push((track, start, tick, key.as_int()));
                        }
                        _ => {}
                    }
                }
                TrackEventKind::Meta(MetaMessage::Marker(s)) => {
                    markers.push((tick, String::from_utf8(s.to_vec()).unwrap()))
                }
                TrackEventKind::Meta(MetaMessage::Tempo(t)) => assert_eq!(t.as_int(), 750000),
                _ => {}
            }
        }
        assert!(active.is_empty());
        assert_eq!(tick, 72 * 480);
    }
    assert_eq!(notes.len(), 86);
    assert_eq!(markers.len(), 8);
    // First exposed pair C-G followed by E-B; D-A arrives only in the third bar.
    for (bar, pcs) in [[0, 7], [4, 11], [2, 9], [0, 7], [2, 9], [4, 11]]
        .iter()
        .enumerate()
    {
        let actual: Vec<_> = notes
            .iter()
            .filter(|n| n.1 == bar as u32 * 1920)
            .map(|n| n.3 % 12)
            .collect();
        assert_eq!(actual, *pcs);
    }
    // Two real breaths break the held C-G at tick 15230 and its second entry;
    // preserve explicit gaps rather than claiming a single uninterrupted span.
    for track in [1, 2] {
        let held: Vec<_> = notes
            .iter()
            .filter(|n| n.0 == track && n.1 >= 24 * 480 && n.1 < 40 * 480)
            .collect();
        assert_eq!(held.len(), 2);
        assert_eq!(held[0].2, 24 * 480 + 3710);
        assert_eq!(held[1].1, 32 * 480);
    }
    let route = [[2, 9], [3, 9], [4, 9], [5, 9], [5, 10], [5, 11], [6, 11]];
    for (step, pcs) in route.iter().enumerate() {
        let tick = (24 + 2 * step as u32) * 480;
        let actual: Vec<_> = notes
            .iter()
            .filter(|n| [3, 4].contains(&n.0) && n.1 == tick)
            .map(|n| n.3 % 12)
            .collect();
        assert_eq!(actual, *pcs);
    }
    for (i, cost) in [34, 35, 35].into_iter().enumerate() {
        let mut chords = Vec::new();
        for n in 0..4 {
            let t = (40 + 8 * i as u32 + 2 * n) * 480;
            let v: Vec<_> = notes
                .iter()
                .filter(|v| [1, 2, 3, 6].contains(&v.0) && v.1 == t)
                .map(|v| v.3)
                .collect();
            assert_eq!(v.len(), 4);
            assert_eq!(v[3], [62, 69, 64, 71][n as usize]);
            chords.push(v);
        }
        let total: u32 = chords
            .windows(2)
            .map(|w| {
                w[0].iter()
                    .zip(&w[1])
                    .map(|(&a, &b)| u32::from(a.abs_diff(b)))
                    .sum::<u32>()
            })
            .sum();
        assert_eq!(total, cost);
    }
    println!("PASS: seven tracks, 86 paired attacks, 72 beats / 54 seconds, eight markers; six exposed dyads, all seven held-route stages, explicit held-part breaths and recomputed 34/35/35 movement costs.");
}
