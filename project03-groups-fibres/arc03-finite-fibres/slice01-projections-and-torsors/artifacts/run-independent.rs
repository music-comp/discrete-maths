//! Build and run independent.rs through Cargo against an unpacked package.
use std::{env, fs, path::Path, process::Command};

fn run(command: &mut Command) {
    println!("RUN {command:?}");
    assert!(command.status().unwrap().success(), "{command:?}");
}

fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 4, "run-independent PACKAGE CLIENT INDEPENDENT_RS");
    let package = Path::new(&args[1]);
    let client = Path::new(&args[2]);
    fs::create_dir_all(client.join("src")).unwrap();
    fs::copy(&args[3], client.join("src/main.rs")).unwrap();
    fs::write(client.join("Cargo.toml"), format!(
        "[package]\nname = \"independent-fibre-review\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nmusic-comp-discrete-maths = {{ path = {package:?} }}\n"
    )).unwrap();
    run(Command::new("cargo").current_dir(client).args(["generate-lockfile", "--offline"]));
    run(Command::new("cargo").current_dir(client).args(["run", "--locked", "--offline"]));
}
