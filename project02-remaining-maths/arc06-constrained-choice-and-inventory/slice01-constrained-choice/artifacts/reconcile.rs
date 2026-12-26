//! Compare immutable native and staged outputs from replay.rs with the Arc05 control.
use std::{env, fs, path::Path};
fn same(a: &Path, b: &Path) {
    let x = fs::read(a).unwrap_or_else(|e| panic!("{} {e}", a.display()));
    let y = fs::read(b).unwrap_or_else(|e| panic!("{} {e}", b.display()));
    assert!(
        x == y,
        "{} vs {} length {} / {}, first differing byte {:?}",
        a.display(),
        b.display(),
        x.len(),
        y.len(),
        x.iter().zip(&y).position(|(a, b)| a != b)
    );
}
fn main() {
    let [a, b]: [String; 2] = env::args().skip(1).collect::<Vec<_>>().try_into().unwrap();
    let (base, after) = (Path::new(&a), Path::new(&b));
    let mut count = 0;
    let mut bytes = 0;
    for f in fs::read_dir(base).unwrap() {
        let path = f.unwrap().path();
        if !path.extension().is_some_and(|x| x == "out") {
            continue;
        }
        same(&path, &after.join(path.file_name().unwrap()));
        count += 1;
        bytes += path.metadata().unwrap().len();
    }
    assert_eq!(count, 31);
    for f in ["Four-returns.mid", "When-F-moves.mid"] {
        same(&base.join(f), &after.join(f));
    }
    let report = fs::read_to_string(after.join("independent.out")).unwrap();
    for mark in ["7225", "3280", "384", "142086", "228", "28224"] {
        assert!(report.contains(mark), "{report}");
    }
    println!("{count} matching files, {bytes} bytes, both MIDI files identical\n{report}");
}
