//! Run in the replay Cargo client, with the shipped four_returns directory
//! and a new scratch path. Change only a release time in a copy.
use midly::{MidiMessage, Smf, TrackEventKind};
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [original, scratch] = args.as_slice() else {
        panic!("expected original example directory and fresh output path");
    };
    fs::create_dir(scratch).unwrap();
    let exe = env::current_exe().unwrap().with_file_name("composition");
    let run = || Command::new(&exe).arg(scratch).output().unwrap();
    for name in ["catalogue.txt", "walk.txt", "Four-returns.mid"] {
        fs::copy(original.join(name), scratch.join(name)).unwrap();
    }
    assert!(run().status.success());
    let path = scratch.join("Four-returns.mid");
    let bytes = fs::read(&path).unwrap();
    let mut score = Smf::parse(&bytes).unwrap();
    let release = score.tracks[1]
        .iter_mut()
        .rev()
        .find(|e| {
            matches!(
                e.kind,
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOff { .. },
                    ..
                }
            )
        })
        .unwrap();
    let duration = release.delta.as_int();
    assert!(duration > 1);
    release.delta = (duration - 1).into();
    let end = score.tracks[1].last_mut().unwrap();
    end.delta = (end.delta.as_int() + 1).into();
    score.save(&path).unwrap();
    let result = run();
    assert!(!result.status.success());
    let detail = String::from_utf8(result.stderr).unwrap();
    assert!(
        detail.contains("assertion") && detail.contains("32639") && detail.contains("32640"),
        "{detail}"
    );
    fs::write(path, bytes).unwrap();
    assert!(run().status.success());
    println!(
        "GF11 accepts original, rejects final release one tick early at unchanged track length, accepts restored copy"
    );
}
