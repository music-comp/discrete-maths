//! Rebuild Project05 acceptance from the clean release checkout and planning evidence.
//! rustc --edition 2024 suite.rs -o /tmp/p05 && /tmp/p05 RELEASE PROJECT05 NEW_OUTPUT
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn run(c: &mut Command) {
    assert!(c.status().unwrap().success(), "failed {c:?}");
}

fn same(a: &Path, b: &Path) {
    assert!(
        fs::read(a).unwrap() == fs::read(b).unwrap(),
        "mismatch {a:?} {b:?}"
    );
}

fn main() {
    let args = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let [src, p, out] = args.as_slice() else {
        panic!("RELEASE PROJECT05 NEW_OUTPUT")
    };
    assert!(args.iter().all(|v| v.is_absolute()));
    let pin = Command::new("git")
        .current_dir(src)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert_eq!(pin.stdout, b"5b3152b6b2e8106d32ba92b1be94a692fd15cd41\n");
    fs::create_dir(out).unwrap();
    let dist = out.join("run");
    let mut music = vec![];
    for (i, (name, program, files)) in [
        ("integer-lifts", "matrix.rs", &["One-Floor-Higher.mid"][..]),
        ("transporters", "replay.rs", &["Eight-Ways-Across.mid"][..]),
        (
            "registered-returns",
            "replay.rs",
            &["Forty-Eight-Steps.mid", "Forty-Eight-Steps.reference.mid"][..],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let n = i + 1;
        let root = p.join(format!("arc{n:02}-{name}"));
        let fixtures = root.join("artifacts");
        let slice = root.join(format!("slice01-{name}/artifacts"));
        let bin = out.join(format!("arc{n}"));
        run(Command::new("rustc")
            .args(["--edition", "2024"])
            .arg(slice.join(program))
            .arg("-o")
            .arg(&bin));
        let mut cmd = Command::new(bin);
        if n == 1 {
            cmd.arg(src);
        }
        run(cmd.arg(&dist).arg(if n == 1 { &fixtures } else { &slice }));
        for f in files {
            music.push((fixtures.join(f), dist.join(f)));
        }
    }
    let evidence = p.join("artifacts/acceptance");
    let client = dist.join("client");
    let score = dist.join("dist/music-comp-discrete-maths-0.1.0/examples/four_returns");
    for f in ["walk.txt", "Four-returns.mid"] {
        same(
            &p.parent().unwrap().join("artifacts/four-returns").join(f),
            &score.join(f),
        );
    }
    let check = out.join("catalogue");
    run(Command::new("rustc")
        .args(["--edition", "2024"])
        .arg(
            p.parent()
                .unwrap()
                .join("artifacts/check-musical-transport.rs"),
        )
        .arg("-o")
        .arg(&check));
    run(Command::new(check).current_dir(score));
    for (a, b) in music {
        same(&a, &b);
    }
    // Probe the other pinned caller alongside the package without combining branches.
    let d3 = Command::new("git")
        .current_dir(src)
        .args([
            "show",
            "7b48ba9fde71018741b0deab995296160a6f10f1:src/logarithmic.rs",
        ])
        .output()
        .unwrap();
    assert!(
        d3.status.success(),
        "fetch the pinned Project04 object first"
    );
    let module = client.join("src/bin/d3-check");
    fs::create_dir(&module).unwrap();
    fs::write(module.join("logarithmic.rs"), d3.stdout).unwrap();
    fs::copy(evidence.join("d3-check.rs"), module.join("main.rs")).unwrap();
    for name in ["composition", "counterflight", "d3-check"] {
        let file = format!("{name}.rs");
        if name != "d3-check" {
            fs::copy(evidence.join(&file), client.join("src/bin").join(file)).unwrap();
        }
        for release in [false, true] {
            let mut cmd = Command::new("cargo");
            cmd.current_dir(&client)
                .env("CARGO_TARGET_DIR", client.join("target"))
                .args(["run", "--locked", "--offline", "--bin", name]);
            if release {
                cmd.arg("--release");
            }
            if name == "counterflight" {
                cmd.arg("--").arg(&dist);
            }
            run(&mut cmd);
            if name == "counterflight" {
                same(
                    &evidence.join("Counterflight.mid"),
                    &dist.join("Counterflight.mid"),
                );
            }
        }
    }
    println!("Project05 package, composition and five performances verified");
}
