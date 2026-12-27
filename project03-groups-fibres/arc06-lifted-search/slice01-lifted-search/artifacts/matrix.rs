//! Run on a clean, committed source tree with an empty output path.
//! Arguments: SOURCE OUT MT SEARCH_RS. Build with --cfg performance for Slice02.
use std::{env, fs, path::Path, process::Command};
fn run(c: &mut Command) {
    println!("RUN {c:?}");
    assert!(c.status().unwrap().success(), "{c:?}");
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    let (src, scratch, mt) = (&args[1], Path::new(&args[2]), &args[3]);
    let cargo = |s: &str| {
        run(Command::new("cargo")
            .current_dir(src)
            .env("CARGO_NET_OFFLINE", "true")
            .env("CARGO_TARGET_DIR", scratch.join("target"))
            .env("RUSTDOCFLAGS", "-D warnings")
            .args(s.split_whitespace()));
    };
    cargo("--version");
    cargo("fmt --all -- --check");
    cargo("clippy --locked --all-targets --all-features -- -D warnings");
    cargo("test --locked --all-features");
    cargo("test --locked --release --all-features");
    cargo("doc --locked --no-deps --all-features");
    cargo("package --locked --list");
    cargo("package --locked");
    let dist = scratch.join("dist");
    fs::create_dir_all(&dist).unwrap();
    let name = "music-comp-discrete-maths-0.1.0";
    let archive = scratch.join("target/package").join(format!("{name}.crate"));
    run(Command::new("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(&dist));
    let pkg = dist.join(name);
    for path in [
        "src/transport/search.rs",
        "tests/search.rs",
        "src/graph/cycles.rs",
        "tests/cycles.rs",
        "src/transport.rs",
        "tests/transport.rs",
        "tests/holonomy.rs",
        "src/lib.rs",
        "src/graph.rs",
        "src/fibre.rs",
        "tests/fibres.rs",
        "src/group.rs",
        "tests/groups.rs",
        "src/traversal/transposition.rs",
        "tests/transposition.rs",
        "README.md",
        "NOTICE.md",
        "LICENSE",
    ] {
        assert_eq!(
            fs::read(pkg.join(path)).unwrap(),
            fs::read(Path::new(src).join(path)).unwrap()
        );
    }
    run(Command::new("cargo")
        .current_dir(&pkg)
        .args(["build", "--locked", "--offline"]));
    let fixtures = Path::new(&args[4]).parent().unwrap();
    if cfg!(performance) {
        let relative = "examples/four_returns";
        for name in ["catalogue.txt", "walk.txt", "Four-returns.mid"] {
            let expected = fs::read(fixtures.join(name)).unwrap();
            assert_eq!(fs::read(pkg.join(relative).join(name)).unwrap(), expected);
            assert_eq!(
                fs::read(Path::new(src).join(relative).join(name)).unwrap(),
                expected
            );
        }
        assert_eq!(
            fs::read(pkg.join(relative).join("main.rs")).unwrap(),
            fs::read(Path::new(src).join(relative).join("main.rs")).unwrap()
        );
        assert!(
            fs::read_to_string(pkg.join("README.md"))
                .unwrap()
                .contains("examples/four_returns/Four-returns.mid")
        );
        let mut outputs = Vec::new();
        for dir in [Path::new(src), pkg.as_path()] {
            let x = Command::new("cargo")
                .current_dir(dir)
                .env(
                    "CARGO_TARGET_DIR",
                    if dir == pkg {
                        pkg.join("target")
                    } else {
                        scratch.join("target")
                    },
                )
                .args(["run", "--locked", "--offline", "--example", "four_returns"])
                .output()
                .unwrap();
            assert!(x.status.success(), "{}", String::from_utf8_lossy(&x.stderr));
            assert!(!x.stdout.is_empty());
            outputs.push(x.stdout);
        }
        assert_eq!(outputs[0], outputs[1]);
        fs::write(scratch.join("performance.txt"), &outputs[0]).unwrap();
        println!("Performance output matched, {} bytes", outputs[0].len());
        let midi = scratch.join("midi");
        fs::create_dir_all(midi.join("check/src")).unwrap();
        for name in ["Four-returns.mid", "walk.txt"] {
            fs::copy(pkg.join(relative).join(name), midi.join(name)).unwrap();
        }
        for name in ["check/Cargo.toml", "check/Cargo.lock", "check/src/main.rs"] {
            fs::copy(fixtures.join(name), midi.join(name)).unwrap();
        }
        run(Command::new("cargo").current_dir(midi.join("check")).args([
            "run",
            "--locked",
            "--offline",
        ]));
    }
    let client = scratch.join("client");
    fs::create_dir_all(client.join("src")).unwrap();
    fs::write(
        client.join("Cargo.toml"),
        format!(
            r#"[package]
name = "actual-catalogue"
version = "0.0.0"
edition = "2024"
[dependencies]
music-comp-discrete-maths = {{path={pkg:?}}}
music-comp-mt = {{path="{mt}/crates/mt"}}
[patch.crates-io]
music-comp-discrete-maths = {{path={pkg:?}}}
"#
        ),
    )
    .unwrap();
    fs::copy(pkg.join("README.md"), client.join("README.md")).unwrap();
    fs::write(
        client.join("src/lib.rs"),
        "#![doc = include_str!(\"../README.md\")]\n",
    )
    .unwrap();
    fs::copy(
        Path::new(&args[4]).with_file_name("walk.txt"),
        client.join("src/walk.txt"),
    )
    .unwrap();
    fs::copy(
        fixtures.join("catalogue.txt"),
        client.join("src/catalogue.txt"),
    )
    .unwrap();
    fs::copy(&args[4], client.join("src/main.rs")).unwrap();
    run(Command::new("cargo")
        .current_dir(&client)
        .args(["generate-lockfile", "--offline"]));
    let lock = fs::read_to_string(client.join("Cargo.lock")).unwrap();
    assert_eq!(
        lock.matches("name = \"music-comp-discrete-maths\"").count(),
        1
    );
    run(Command::new("cargo").current_dir(&client).args([
        "tree",
        "--locked",
        "--offline",
        "--depth",
        "2",
    ]));
    run(Command::new("cargo").current_dir(&client).args([
        "test",
        "--doc",
        "--locked",
        "--offline",
    ]));
    run(Command::new("cargo")
        .current_dir(&client)
        .args(["run", "--locked", "--offline"]));
}
