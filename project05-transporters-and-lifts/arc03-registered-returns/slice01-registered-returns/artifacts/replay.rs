//! After Arc01 matrix and Arc02 replay, run this check on the same distribution.
//! Use absolute paths to the output and to this directory.
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let out = args.next().unwrap();
    let artifacts = args.next().unwrap();
    assert!(out.is_absolute() && artifacts.is_absolute());
    let package = out.join("dist/music-comp-discrete-maths-0.1.0");
    let client = out.join("client");
    let bin = client.join("src/bin");
    let music = bin.join("registered");
    fs::create_dir_all(&music).unwrap();
    for (name, dst) in [
        ("registered.rs", music.join("main.rs")),
        ("performance.rs", music.join("performance.rs")),
        ("oracle.rs", bin.join("independent.rs")),
    ] {
        fs::copy(artifacts.join(name), dst).unwrap();
    }
    for optimized in [false, true] {
        let run = |root: &std::path::Path, args: &str| {
            let mut cmd = Command::new("cargo");
            cmd.current_dir(root)
                .env("CARGO_TARGET_DIR", root.join("target"))
                .args(args.split_whitespace())
                .args(["--locked", "--offline"]);
            if optimized {
                cmd.arg("--release");
            }
            cmd
        };
        assert!(
            run(
                &package,
                "test --test integer_lifts --test search --test transport"
            )
            .status()
            .unwrap()
            .success()
        );
        assert!(
            run(&client, "run --bin independent")
                .status()
                .unwrap()
                .success()
        );
        let midi = out.join(if optimized {
            "again-steps.mid"
        } else {
            "Forty-Eight-Steps.mid"
        });
        assert!(
            run(&client, "run --bin registered")
                .arg("--")
                .arg(package.join("examples/four_returns"))
                .arg(midi)
                .status()
                .unwrap()
                .success()
        );
    }
    assert_eq!(
        fs::read(out.join("Forty-Eight-Steps.mid")).unwrap(),
        fs::read(out.join("again-steps.mid")).unwrap()
    );
    assert_eq!(
        fs::read(out.join("Forty-Eight-Steps.reference.mid")).unwrap(),
        fs::read(out.join("again-steps.reference.mid")).unwrap()
    );
    println!("PASS registered clients and matched performances");
}
