//! The Other Stair, for four winds, on the two routes computed by search.rs.
//! Read its output, score held notes and parse the resulting MIDI a second time.
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use std::{env, fs};
fn event<'a>(dt: u32, kind: TrackEventKind<'a>) -> TrackEvent<'a> {
    TrackEvent {
        delta: dt.into(),
        kind,
    }
}
const Q: u32 = 480;
const END: u32 = 68 * Q;
fn at(step: usize) -> u32 {
    if step == 48 {
        return 64 * Q;
    }
    // Sixteen beats per phrase. The descending phrases mirror the accents.
    let ticks = [0, 4, 7, 9, 12, 16, 24, 28, 30, 32, 39, 44, 52];
    let i = step % 12;
    let local = if step < 24 || i == 0 {
        ticks[i]
    } else {
        64 - ticks[12 - i]
    };
    (step as u32 / 12 * 64 + local) * 120
}
fn main() {
    let log =
        fs::read_to_string(env::args().nth(1).expect("pass the catalogue output file")).unwrap();
    let mut score: Vec<[u8; 4]> = vec![];
    for line in log.lines().filter_map(|s| s.strip_prefix("Stair ")) {
        let mut it = line.split_whitespace();
        assert_eq!(it.next().unwrap().parse::<usize>().unwrap(), score.len());
        score.push(std::array::from_fn(|_| {
            it.next().unwrap().parse::<u8>().unwrap()
        }));
        assert!(it.next().is_none());
    }
    assert_eq!(score.len(), 49);
    assert_eq!(score[0], score[48]);
    for (i, pair) in score.windows(2).enumerate() {
        let delta: Vec<i16> = (0..4)
            .map(|v| pair[1][v] as i16 - pair[0][v] as i16)
            .filter(|&d| d != 0)
            .collect();
        assert_eq!(delta, [if i < 24 { 1 } else { -1 }]);
        assert!(at(i) < at(i + 1));
    }
    let meta = TrackEventKind::Meta;
    let mut file = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let mut markers = vec![
        event(0, meta(MetaMessage::TrackName(b"The Other Stair"))),
        event(0, meta(MetaMessage::Tempo(625000.into()))),
        event(0, meta(MetaMessage::TimeSignature(4, 2, 24, 8))),
    ];
    for (i, name) in [
        "I. The known ascent",
        "II. The other stair",
        "III. First path down",
        "IV. Second path down",
    ]
    .iter()
    .enumerate()
    {
        markers.push(event(
            if i == 0 { 0 } else { 16 * Q },
            meta(MetaMessage::Marker(name.as_bytes())),
        ));
    }
    markers.push(event(20 * Q, meta(MetaMessage::EndOfTrack)));
    file.tracks.push(markers);
    let dynamic = [52u8, 67, 78, 65, 45];
    for (v, (name, program)) in [
        ("Bassoon", 70),
        ("Clarinet", 71),
        ("Oboe", 68),
        ("Flute", 73),
    ]
    .into_iter()
    .enumerate()
    {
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
        ];
        let mut last = 0;
        for i in 0..49 {
            if i != 0 && score[i][v] == score[i - 1][v] {
                continue;
            }
            let t = at(i);
            if i != 0 {
                tr.push(event(
                    t - last,
                    midi(MidiMessage::NoteOff {
                        key: score[i - 1][v].into(),
                        vel: 40.into(),
                    }),
                ));
            }
            let bar = i / 12;
            let vel = if i == 48 {
                dynamic[4]
            } else {
                ((dynamic[bar] as u32 * (12 - i % 12) as u32
                    + dynamic[bar + 1] as u32 * (i % 12) as u32)
                    / 12) as u8
            };
            let vel = vel + [5, 1, 0, 3][v] + if t.is_multiple_of(Q) { 5 } else { 0 };
            tr.push(event(
                0,
                midi(MidiMessage::NoteOn {
                    key: score[i][v].into(),
                    vel: vel.into(),
                }),
            ));
            last = t;
        }
        let decay = [0, 85, 205, 330][v];
        tr.push(event(
            END - last - decay,
            midi(MidiMessage::NoteOff {
                key: score[48][v].into(),
                vel: 32.into(),
            }),
        ));
        tr.push(event(decay, meta(MetaMessage::EndOfTrack)));
        file.tracks.push(tr);
    }
    let mut bytes = vec![];
    file.write_std(&mut bytes).unwrap();
    let read = Smf::parse(&bytes).unwrap();
    assert_eq!(read.tracks.len(), 5);
    for (v, track) in read.tracks.iter().skip(1).enumerate() {
        let expected: Vec<_> = (0..49)
            .filter(|&i| i == 0 || score[i - 1][v] != score[i][v])
            .map(|i| (at(i), score[i][v]))
            .collect();
        let (mut tick, mut active, mut attacks) = (0, None, Vec::new());
        for e in track {
            tick += e.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = e.kind {
                assert_eq!(channel.as_int() as usize, v);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert!(vel.as_int() > 0);
                        assert!(active.replace(key.as_int()).is_none());
                        attacks.push((tick, key.as_int()));
                    }
                    MidiMessage::NoteOff { key, .. } => {
                        assert_eq!(active.take(), Some(key.as_int()));
                        assert_eq!(
                            tick,
                            expected
                                .get(attacks.len())
                                .map_or(END - [0, 85, 205, 330][v], |x| x.0)
                        );
                    }
                    _ => (),
                }
            }
        }

        assert_eq!(attacks, expected);
        assert_eq!((tick, active), (END, None));
        println!("part {} has {} attacks", v + 1, attacks.len());
    }
    fs::write("the-other-stair.mid", bytes).unwrap();
}
