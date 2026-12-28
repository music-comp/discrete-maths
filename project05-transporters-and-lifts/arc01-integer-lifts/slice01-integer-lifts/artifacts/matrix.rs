//! From a committed checkout. Arguments: SOURCE NEW_OUTPUT ARC_ARTIFACTS.
//! Build using rustc --edition 2024. Run once for each installed toolchain.
use std::{env, fs, path::Path, process::Command};
const PACKAGE: &str = "music-comp-discrete-maths-0.1.0";
fn run(cmd: &mut Command) {
    println!("RUN {cmd:?}");
    assert!(cmd.status().unwrap().success(), "{cmd:?}");
}
fn capture(cmd: &mut Command) -> Vec<u8> {
    let output = cmd.output().unwrap();
    assert!(
        output.status.success(),
        "{cmd:?} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}
fn verify(src: &Path, pkg: &Path) {
    if src.is_dir() {
        for entry in fs::read_dir(src).unwrap() {
            let file = entry.unwrap();
            verify(&file.path(), &pkg.join(file.file_name()));
        }
    } else {
        assert!(fs::read(src).unwrap() == fs::read(pkg).unwrap(), "{src:?}");
    }
}
fn main() {
    let a = env::args().collect::<Vec<_>>();
    let (src, out, fixtures) = (Path::new(&a[1]), Path::new(&a[2]), Path::new(&a[3]));
    assert!(src.is_absolute() && out.is_absolute() && fixtures.is_absolute());
    fs::create_dir(out).unwrap();
    let git = |args: &str| {
        String::from_utf8(capture(
            Command::new("git")
                .current_dir(src)
                .args(args.split_whitespace()),
        ))
        .unwrap()
    };
    assert!(git("status --porcelain").is_empty());
    let head = git("rev-parse HEAD");
    println!("{}{}", head, git("rev-parse HEAD^{tree}"));
    let cargo = |dir: &Path, args: &str| {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(dir)
            .env("CARGO_NET_OFFLINE", "true")
            .env("RUSTDOCFLAGS", "-D warnings")
            .env(
                "CARGO_TARGET_DIR",
                if dir == src {
                    out.join("target")
                } else {
                    dir.join("target")
                },
            )
            .args(args.split_whitespace());
        cmd
    };
    run(Command::new("rustc").arg("-Vv"));
    for args in [
        "--version",
        "fmt --all -- --check",
        "clippy --locked --all-targets --all-features -- -D warnings",
        "test --locked --all-features",
        "test --locked --release --all-features",
        "doc --locked --no-deps --all-features",
        "package --locked --list",
        "package --locked",
    ] {
        run(&mut cargo(src, args));
    }
    let dist = out.join("dist");
    fs::create_dir(&dist).unwrap();
    let archive = out.join("target/package").join(format!("{PACKAGE}.crate"));
    run(Command::new("tar")
        .arg("-xf")
        .arg(&archive)
        .arg("-C")
        .arg(&dist));
    let pkg = dist.join(PACKAGE);
    assert!(
        fs::read_to_string(pkg.join(".cargo_vcs_info.json"))
            .unwrap()
            .contains(head.trim())
    );
    for name in [
        "src",
        "tests",
        "examples",
        "README.md",
        "LICENSE",
        "NOTICE.md",
    ] {
        verify(&src.join(name), &pkg.join(name));
    }
    verify(&src.join("Cargo.toml"), &pkg.join("Cargo.toml.orig"));
    let workflow = fs::read_to_string(src.join(".github/workflows/ci.yml")).unwrap();
    let release = workflow
        .lines()
        .find(|l| l.contains("cargo test --locked --release"))
        .unwrap();
    for file in fs::read_dir(src.join("tests")).unwrap() {
        let path = file.unwrap().path();
        if path.is_file() && path.extension().unwrap() == "rs" {
            let target = path.file_stem().unwrap().to_str().unwrap();
            assert!(
                release
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .windows(2)
                    .any(|p| p == ["--test", target]),
                "{target}"
            );
        }
    }
    run(&mut cargo(&pkg, "test --locked --test integer_lifts"));
    for dir in [src, pkg.as_path()] {
        let replay = capture(&mut cargo(dir, "run --locked --example four_returns"));
        assert_eq!(replay, fs::read(fixtures.join("performance.txt")).unwrap());
        println!("Four Returns baseline matched {} bytes", replay.len());
    }
    let client = out.join("client");
    fs::create_dir_all(client.join("src")).unwrap();
    fs::write(
        client.join("Cargo.toml"),
        format!(
            r#"[package]
name="registered-return"
version="0.0.0"
edition="2024"
[dependencies]
music-comp-discrete-maths={{path={pkg:?}}}
midly={{version="=0.5.3",default-features=false,features=["std","strict"]}}
"#
        ),
    )
    .unwrap();
    fs::copy(pkg.join("README.md"), client.join("README.md")).unwrap();
    fs::write(
        client.join("src/lib.rs"),
        r#"#![doc = include_str!("../README.md")]
"#,
    )
    .unwrap();
    for file in ["main.rs", "duet.rs"] {
        fs::copy(fixtures.join(file), client.join("src").join(file)).unwrap();
    }
    for args in ["generate-lockfile", "tree --locked", "test --doc --locked"] {
        run(&mut cargo(&client, args));
    }
    let midi = out.join("One-Floor-Higher.mid");
    run(cargo(&client, "run --locked --")
        .arg(pkg.join("examples/four_returns"))
        .arg(&midi));
    assert!(git("status --porcelain").is_empty());
    assert_eq!(head, git("rev-parse HEAD"));
    println!("PASS {}", head.trim());
}
