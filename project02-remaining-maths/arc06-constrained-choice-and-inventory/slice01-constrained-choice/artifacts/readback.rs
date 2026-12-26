//! Run alongside the original Four Returns reader, using its locked midly dependency.
use midly::{MidiMessage, Smf, TrackEventKind};
fn main() {
    let bytes = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let score = Smf::parse(&bytes).unwrap();
    assert_eq!(score.tracks.len(), 5);
    assert_eq!(score.header.timing, midly::Timing::Metrical(480.into()));
    let mut decoded = [[[0u8; 4]; 5]; 2];
    for (v, track) in score.tracks.iter().skip(1).enumerate() {
        let mut tick = 0;
        let mut note = None;
        for event in track {
            tick += event.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = event.kind {
                assert_eq!(channel.as_int() as usize, v);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert!(vel.as_int() > 0);
                        assert!(note.replace((tick, key.as_int())).is_none());
                    }
                    MidiMessage::NoteOff { key, .. } => {
                        let (start, pitch) = note.take().unwrap();
                        assert_eq!(key.as_int(), pitch);
                        assert!(start < tick);
                        assert_eq!(start % 960, 0);
                        assert_eq!(tick % 960, 0);
                        for i in start / 960..tick / 960 {
                            let slot = &mut decoded[(i / 6) as usize][(i % 6) as usize][v];
                            assert_eq!(*slot, 0);
                            *slot = pitch;
                        }
                    }
                    MidiMessage::ProgramChange { program } => {
                        assert_eq!(program.as_int(), [70, 71, 68, 73][v])
                    }
                    _ => panic!("unplanned event"),
                }
            }
        }
        assert!(note.is_none());
        assert_eq!(tick, 10560);
    }
    assert_eq!(
        decoded[0],
        [
            [56, 63, 65, 69],
            [56, 63, 65, 72],
            [56, 63, 66, 74],
            [57, 63, 72, 79],
            [58, 63, 73, 81]
        ]
    );
    decoded[0][1][2] = 66;
    assert_eq!(decoded[0], decoded[1]);
    println!("The two five-chord takes differ only at the oboe's second note.");
}
