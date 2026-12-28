//! Run after the Arc01 matrix has created a fresh client and distribution.
//! Arguments are the absolute matrix output and Arc02 artifacts directory.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let out = args.next().unwrap();
    let files = args.next().unwrap();
    assert!(out.is_absolute() && files.is_absolute());
    let pkg = out.join("dist/music-comp-discrete-maths-0.1.0");
    let client = out.join("client");
    let bins = client.join("src/bin");
    fs::create_dir_all(bins.join("eight")).unwrap();
    for name in ["eight.rs", "score.rs"] {
        let dest = match name {
            "eight.rs" => bins.join("eight/main.rs"),
            _ => bins.join("eight/score.rs"),
        };
        fs::copy(files.join(name), dest).unwrap();
    }
    fs::copy(files.join("oracle.rs"), bins.join("oracle.rs")).unwrap();
    for profile in ["", "--release"] {
        let run = |base: &std::path::Path, command: &str| {
            let mut c = Command::new("cargo");
            c.current_dir(base)
                .env("CARGO_NET_OFFLINE", "true")
                .env("CARGO_TARGET_DIR", base.join("target"))
                .args(command.split_whitespace());
            if !profile.is_empty() {
                c.arg(profile);
            }
            c
        };
        assert!(
            run(&pkg, "test --locked --test groups")
                .status()
                .unwrap()
                .success()
        );

        assert!(
            run(&client, "run --locked --bin oracle")
                .status()
                .unwrap()
                .success()
        );
        let midi = out.join(if profile.is_empty() {
            "Eight-Ways-Across.mid"
        } else {
            "again.mid"
        });
        assert!(
            run(&client, "run --locked --bin eight")
                .arg("--")
                .arg(pkg.join("examples/four_returns/catalogue.txt"))
                .arg(midi)
                .status()
                .unwrap()
                .success()
        );
    }
    assert_eq!(
        fs::read(out.join("Eight-Ways-Across.mid")).unwrap(),
        fs::read(out.join("again.mid")).unwrap()
    );
    println!("PASS transporter clients and matched performances");
}
