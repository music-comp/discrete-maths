//! Two Ways Home · a registered-alignment study in concert pitch.
//! Run as a separate binary with the unpacked candidate and midly 0.5.3.
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};
type Quartet = [i64; 4];
fn play(a: PeriodicScale<'_>, b: PeriodicScale<'_>, notes: Quartet) -> Quartet {
    let result = a.map_voices(b, &notes, 0, Some(0..=127)).unwrap();
    std::array::from_fn(|i| result[i].coordinate)
}
fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
    TrackEvent {
        delta: delta.into(),
        kind,
    }
}
fn main() {
    let a = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let b = CyclicSet::new(12, [0, 5, 8, 11]).unwrap();
    let home = PeriodicScale::new(&a, 48).unwrap();
    let low = PeriodicScale::new(&b, 47).unwrap();
    let high = PeriodicScale::new(&b, 48).unwrap();
    let start = [48, 55, 62, 69];
    let mut states = vec![start];
    for target in [low, high] {
        let away = play(home, target, start);
        let back = play(target, home, away);
        assert_eq!(back, start);
        states.extend([away, back]);
    }
    let mut current = start;
    for expected in [
        [50, 57, 67, 72],
        [55, 60, 69, 74],
        [57, 62, 72, 79],
        [60, 67, 74, 81],
    ] {
        let away = play(home, high, current);
        current = play(low, home, away);
        assert_eq!(current, expected);
        states.extend([away, current]);
    }
    assert_eq!(states[1], [47, 53, 60, 68]);
    assert_eq!(states[3], [48, 56, 65, 71]);
    // Give the next player the first entry of each two-bar phrase.
    let offsets = [
        [0, 240, 720, 960],
        [720, 0, 240, 480],
        [0, 480, 240, 0],
        [0, 720, 0, 240],
        [0, 0, 0, 0],
        [0, 240, 480, 960],
        [0, 480, 240, 0],
        [960, 0, 240, 480],
        [240, 0, 480, 0],
        [480, 960, 0, 240],
        [480, 240, 0, 0],
        [240, 480, 960, 0],
        [0, 0, 0, 0],
    ];
    let dynamics = [54, 46, 56, 60, 50, 56, 62, 64, 68, 70, 75, 78, 56];
    const BAR: u32 = 1920;
    let end = BAR * 14;
    let mut score = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    score.tracks.push(vec![
        event(
            0,
            TrackEventKind::Meta(MetaMessage::TrackName(b"Two Ways Home")),
        ),
        event(
            0,
            TrackEventKind::Meta(MetaMessage::TimeSignature(4, 2, 24, 8)),
        ),
        event(0, TrackEventKind::Meta(MetaMessage::Tempo(750000.into()))),
        event(
            0,
            TrackEventKind::Meta(MetaMessage::Marker(b"B2 out and back")),
        ),
        event(
            2 * BAR,
            TrackEventKind::Meta(MetaMessage::Marker(b"C3 out and back")),
        ),
        event(
            2 * BAR,
            TrackEventKind::Meta(MetaMessage::Marker(b"C3 out, B2 back")),
        ),
        event(
            8 * BAR,
            TrackEventKind::Meta(MetaMessage::Marker(b"One octave above")),
        ),
        event(2 * BAR, TrackEventKind::Meta(MetaMessage::EndOfTrack)),
    ]);
    for (voice, (name, program)) in [
        ("Bassoon", 70),
        ("Horn", 60),
        ("Clarinet", 71),
        ("Flute", 73),
    ]
    .into_iter()
    .enumerate()
    {
        let midi = |message| TrackEventKind::Midi {
            channel: (voice as u8).into(),
            message,
        };
        let mut tr = vec![
            event(
                0,
                TrackEventKind::Meta(MetaMessage::TrackName(name.as_bytes())),
            ),
            event(
                0,
                midi(MidiMessage::ProgramChange {
                    program: program.into(),
                }),
            ),
        ];
        let mut cursor = 0;
        for (bar, chord) in states.iter().enumerate() {
            let key = (chord[voice] as u8).into();
            let attack = BAR * bar as u32 + offsets[bar][voice];
            let lead = offsets[bar][voice] == 0;
            let vel = dynamics[bar] + if lead { 7 } else { 0 } - [0, 5, 0, 3][voice];
            let release = if bar == 12 {
                end - [80, 200, 320, 480][voice]
            } else {
                BAR * (bar as u32 + 1) + offsets[bar + 1][voice]
                    - if bar == 3 || bar == 11 { 180 } else { 54 }
            };
            tr.push(event(
                attack - cursor,
                midi(MidiMessage::NoteOn {
                    key,
                    vel: vel.into(),
                }),
            ));
            tr.push(event(
                release - attack,
                midi(MidiMessage::NoteOff {
                    key,
                    vel: 48.into(),
                }),
            ));
            cursor = release;
        }
        tr.push(event(
            end - cursor,
            TrackEventKind::Meta(MetaMessage::EndOfTrack),
        ));
        score.tracks.push(tr);
    }
    let mut bytes = vec![];
    score.write_std(&mut bytes).unwrap();
    // Read the actual bytes back and check each physical line.
    let decoded = Smf::parse(&bytes).unwrap();
    assert_eq!(decoded.tracks.len(), 5);
    for (i, track) in decoded.tracks[1..].iter().enumerate() {
        let (mut tick, mut playing, mut note) = (0, None, 0);
        for e in track {
            tick += e.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = e.kind {
                assert_eq!(channel.as_int() as usize, i);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert!(playing.replace(key).is_none() && vel.as_int() > 0);
                        assert_eq!(tick, note as u32 * BAR + offsets[note][i]);
                        assert_eq!(key.as_int() as i64, states[note][i]);
                        note += 1;
                    }
                    MidiMessage::NoteOff { key, .. } => assert_eq!(playing.take(), Some(key)),
                    _ => (),
                }
            }
        }
        assert_eq!((note, playing, tick), (13, None, end));
    }
    std::fs::write("two-ways-home.mid", bytes).unwrap();
    println!("Two Ways Home, 52 verified attacks in 14 bars, 42 seconds");
}
