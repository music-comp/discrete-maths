//! Check the actual mt-rs workspace against a single unpacked maths crate.
//! Both arguments are absolute paths. The first must be a disposable export.
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [root, maths] = args.as_slice() else {
        panic!("expected MT_EXPORT PACKAGE")
    };
    assert!(!root.join(".git").exists(), "use a clean export");
    let maths = maths.canonicalize().unwrap();
    let patch = format!("patch.crates-io.music-comp-discrete-maths.path={maths:?}");
    let command = |args: &[&str]| {
        let mut cargo = Command::new("cargo");
        cargo
            .current_dir(root)
            .args(["--offline", "--config", &patch])
            .args(args);
        cargo
    };
    let capture = |args: &[&str]| {
        let out = command(args).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    let dep = "music-comp-discrete-maths";
    // Allow Cargo to replace the registry source in this export's lockfile once.
    let _ = capture(&["tree", "-p", "music-comp-mt", "--depth", "1"]);
    let metadata = capture(&["metadata", "--locked", "--format-version", "1"]);
    let path = maths.join("Cargo.toml");
    assert!(metadata.contains(&format!("\"manifest_path\":{path:?}")));
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert_eq!(lock.matches(&format!("name = \"{dep}\"")).count(), 1);
    let tree = capture(&["tree", "--locked", "-i", dep]);
    assert!(
        tree.lines()
            .next()
            .unwrap()
            .contains(maths.to_str().unwrap())
    );
    assert!(tree.contains("music-comp-mt v0.8.0"));
    println!("{tree}");
    assert!(
        command(&["test", "--locked", "--workspace", "--all-features"])
            .status()
            .unwrap()
            .success()
    );
}
