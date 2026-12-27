//! Where Is One? · three passes through the same bass line, concert pitch.
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use music_comp_discrete_maths::{
    fibre::{Projection, Torsor},
    finite::CyclicSet,
    group::{FiniteAction, Permutation, PermutationGroup},
    traversal::PeriodicScale,
};
const BAR: u32 = 1920;
fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
    TrackEvent {
        delta: delta.into(),
        kind,
    }
}
fn main() {
    let set = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let scale = PeriodicScale::new(&set, 48).unwrap();
    let mut states = Vec::new();
    // Store each family in ascending scalar order, reversing quartal numbering.
    for (seed, start) in [([48, 55, 62, 69], 0), ([57, 62, 67, 72], -3)] {
        for k in start..start + 4 {
            states.push(seed.map(|x| scale.shift(x, k).unwrap().coordinate));
        }
    }
    let p = Projection::new(2, vec![0, 0, 0, 0, 1, 1, 1, 1]).unwrap();
    let first = p.first_section().unwrap();
    let other = p.section(&[1, 7]).unwrap();
    let step = Permutation::new(vec![1, 2, 3, 0]).unwrap();
    let group = PermutationGroup::new(4, std::slice::from_ref(&step), 4).unwrap();
    let action = FiniteAction::new(&group, 4, Clone::clone).unwrap();
    let mut notes = Vec::new();
    let mut labels = Vec::new();
    for (base, section) in [(0, &first), (0, &other), (1, &other)] {
        let t = Torsor::new(&p, base, &action).unwrap();
        let zero = section.states()[base];
        let mut id = t.states()[0];
        for _ in 0..4 {
            let coordinate = t.relative(zero, id).unwrap();
            labels.push(coordinate.images()[0]);
            notes.push(states[t.apply(zero, coordinate).unwrap()]);
            id = t.apply(id, &step).unwrap();
        }
        assert_eq!(id, t.states()[0]);
    }
    assert_eq!(labels, [0, 1, 2, 3, 3, 0, 1, 2, 1, 2, 3, 0]);
    println!("{labels:?}\n{notes:?}");
    let end = BAR * 12;
    let mut score = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    let mut guide = vec![
        event(
            0,
            TrackEventKind::Meta(MetaMessage::TrackName(b"Where Is One?")),
        ),
        event(
            0,
            TrackEventKind::Meta(MetaMessage::TimeSignature(4, 2, 24, 8)),
        ),
        event(0, TrackEventKind::Meta(MetaMessage::Tempo(750000.into()))),
    ];
    let markers: [&[u8]; 12] = [
        b"Fifths C=0 | 0",
        b"1",
        b"2",
        b"3",
        b"Fifths D=0 | 3",
        b"0",
        b"1",
        b"2",
        b"Fourths A=0 | 1",
        b"2",
        b"3",
        b"0",
    ];
    for (i, m) in markers.into_iter().enumerate() {
        assert_eq!(m.last().copied(), Some(b'0' + labels[i] as u8));
        guide.push(event(
            if i == 0 { 0 } else { BAR },
            TrackEventKind::Meta(MetaMessage::Marker(m)),
        ));
    }
    guide.push(event(BAR, TrackEventKind::Meta(MetaMessage::EndOfTrack)));
    score.tracks.push(guide);
    // Bassoon establishes the pulse. The upper voices trade the first answer.
    let attack = [
        [0, 240, 480, 960],
        [0, 720, 240, 0],
        [0, 0, 720, 480],
        [0, 480, 240, 0],
    ];
    let breath = [
        [70, 120, 65, 40],
        [40, 55, 130, 180],
        [45, 65, 40, 80],
        [110, 240, 380, 520],
    ];
    let contour = [
        [55, 47, 54, 49],
        [63, 49, 62, 61],
        [68, 62, 67, 64],
        [51, 42, 48, 52],
    ];
    for (v, (name, program)) in [
        ("Bassoon", 70),
        ("Horn", 60),
        ("Clarinet", 71),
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
        for (i, chord) in notes.iter().enumerate() {
            let k = i % 4;
            let key = (chord[v] as u8).into();
            let on = BAR * i as u32 + attack[k][v];
            let off =
                BAR * (i as u32 + 1) + if k == 3 { 0 } else { attack[k + 1][v] } - breath[k][v];
            tr.push(event(
                on - cursor,
                midi(MidiMessage::NoteOn {
                    key,
                    vel: contour[k][v].into(),
                }),
            ));
            tr.push(event(
                off - on,
                midi(MidiMessage::NoteOff {
                    key,
                    vel: 48.into(),
                }),
            ));
            cursor = off;
        }
        tr.push(event(
            end - cursor,
            TrackEventKind::Meta(MetaMessage::EndOfTrack),
        ));
        score.tracks.push(tr);
    }
    let mut bytes = vec![];
    score.write_std(&mut bytes).unwrap();
    let decoded = Smf::parse(&bytes).unwrap();
    assert_eq!(decoded.tracks.len(), 5);
    for (v, tr) in decoded.tracks[1..].iter().enumerate() {
        let (mut tick, mut live, mut n) = (0, None, 0);
        let mut passes = [vec![], vec![], vec![]];
        for e in tr {
            tick += e.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = e.kind {
                assert_eq!(channel.as_int() as usize, v);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert!(live.replace(key).is_none() && vel.as_int() > 0);
                        assert_eq!(key.as_int() as i64, notes[n][v]);
                        assert_eq!(tick, n as u32 * BAR + attack[n % 4][v]);
                        n += 1;
                    }
                    MidiMessage::NoteOff { key, .. } => assert_eq!(live.take(), Some(key)),
                    _ => continue,
                }
                passes[(tick / (4 * BAR)) as usize].push((tick % (4 * BAR), message));
            }
        }
        assert_eq!((tick, live, n), (end, None, 12));
        assert_eq!(passes[0], passes[1]);
        assert_eq!(passes[0] == passes[2], v < 2);
    }
    std::fs::write("where-is-one.mid", bytes).unwrap();
    println!(
        "48 attacks, 36 seconds. Identical first two passes. Bassoon and horn unchanged throughout."
    );
}
