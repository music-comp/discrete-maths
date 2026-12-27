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
    fs::copy(&args[4], client.join("src/main.rs")).unwrap();
    run(Command::new("cargo")
        .current_dir(&client)
        .args(["generate-lockfile", "--offline"]));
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
