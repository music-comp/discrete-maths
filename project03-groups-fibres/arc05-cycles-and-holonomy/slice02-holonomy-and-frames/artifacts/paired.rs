//! Reproduce the ordered and integral checks with both distributions unpacked.
//! Arguments are the maths package root, mt package root, first and second
//! artifact directories, and a fresh path for the combined client.
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    let paths: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [maths, mt, one, two, out] = paths.as_slice() else {
        panic!("expected MATHS MT FIRST SECOND OUT")
    };
    let maths = maths.canonicalize().unwrap();
    let mt = mt.canonicalize().unwrap();
    assert!(!out.exists(), "use a fresh client path");
    assert_eq!(
        fs::read(one.join("walk.txt")).unwrap(),
        fs::read(two.join("walk.txt")).unwrap()
    );
    fs::create_dir_all(out.join("src/bin")).unwrap();
    fs::write(
        out.join("Cargo.toml"),
        format!(
            r#"[package]
name="arc-five-replay"
version="0.0.0"
edition="2024"
publish=false
[dependencies]
music-comp-discrete-maths={{path={maths:?}}}
music-comp-mt={{path={mt:?}}}
midly={{version="=0.5.3",default-features=false,features=["std","strict"]}}
[patch.crates-io]
music-comp-discrete-maths={{path={maths:?}}}
"#
        ),
    )
    .unwrap();
    fs::copy(maths.join("README.md"), out.join("README.md")).unwrap();
    fs::write(
        out.join("src/lib.rs"),
        "#![doc=include_str!(\"../README.md\")]\n",
    )
    .unwrap();
    let bin = out.join("src/bin");
    fs::copy(two.join("walk.txt"), bin.join("walk.txt")).unwrap();
    let programs = [
        (one, "catalogue1", "cycles"),
        (one, "independent", "cycle-oracle"),
        (two, "catalogue2", "returns"),
        (two, "independent", "return-oracle"),
        (two, "arc-probe", "conjugation"),
        (two, "the-hinge", "the-hinge"),
    ];
    for (dir, source, name) in programs {
        fs::copy(
            dir.join(format!("{source}.rs")),
            bin.join(format!("{name}.rs")),
        )
        .unwrap();
    }
    let cargo = |args: &[&str]| {
        let result = Command::new("cargo")
            .current_dir(out)
            .env("CARGO_NET_OFFLINE", "true")
            .env("RUSTDOCFLAGS", "-D warnings")
            .args(args)
            .status()
            .unwrap();
        assert!(result.success(), "{args:?}");
    };
    cargo(&["generate-lockfile"]);
    cargo(&["tree", "--locked", "--depth", "2"]);
    let lock = fs::read_to_string(out.join("Cargo.lock")).unwrap();
    assert_eq!(
        lock.matches("name = \"music-comp-discrete-maths\"").count(),
        1
    );
    cargo(&["test", "--doc", "--locked"]);
    for (_, _, name) in programs {
        cargo(&["run", "--locked", "--bin", name]);
    }
    assert_eq!(
        fs::read(out.join("the-hinge.mid")).unwrap(),
        fs::read(two.join("the-hinge.mid")).unwrap()
    );
    println!("Combined package replay passed, MIDI identical");
}
