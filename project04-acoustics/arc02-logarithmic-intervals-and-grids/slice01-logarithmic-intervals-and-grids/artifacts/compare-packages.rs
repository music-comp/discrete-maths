use std::{fs, path::Path};
fn compare(left: &Path, right: &Path, root: &Path) {
    let mut entries = fs::read_dir(left).unwrap().map(|entry| entry.unwrap().path()).collect::<Vec<_>>();
    entries.sort();
    for file in entries {
        let other = right.join(file.file_name().unwrap());
        assert!(other.exists(), "missing {}", other.display());
        if file.is_dir() { compare(&file, &other, root); }
        else if fs::read(&file).unwrap() != fs::read(&other).unwrap() {
            let relative = file.strip_prefix(root).unwrap();
            println!("different: {}", relative.display());
            assert_eq!(relative.to_str(), Some("Cargo.toml"));
            println!("stable manifest:\n{}", fs::read_to_string(&file).unwrap());
            println!("MSRV manifest:\n{}", fs::read_to_string(&other).unwrap());
        }
    }
    assert_eq!(fs::read_dir(left).unwrap().count(), fs::read_dir(right).unwrap().count());
}
fn main() {
    let stable = Path::new("/private/tmp/overtones.8hLLskFt/sol/d-stable/dist/music-comp-discrete-maths-0.1.0");
    let msrv = Path::new("/private/tmp/overtones.8hLLskFt/sol/d-msrv/dist/music-comp-discrete-maths-0.1.0");
    compare(stable, msrv, stable);
    println!("Package source/test/docs/lockfile identity verified; any generated manifest difference shown above");
}
