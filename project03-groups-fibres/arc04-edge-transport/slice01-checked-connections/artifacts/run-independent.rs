//! Usage: run-independent UNPACKED_PACKAGE INDEPENDENT_RS SCRATCH_CLIENT
//! Select the compiler with RUSTUP_HOME before running this Rust helper.
use std::{env, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    assert_eq!(
        args.len(),
        3,
        "package, oracle source, scratch client required"
    );
    let package = fs::canonicalize(&args[0])?;
    let client = PathBuf::from(&args[2]);
    fs::create_dir_all(client.join("src"))?;
    fs::write(
        client.join("Cargo.toml"),
        format!(
            "[package]\nname = \"independent-transport-probe\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nmusic-comp-discrete-maths = {{ path = {package:?} }}\n"
        ),
    )?;
    fs::copy(&args[1], client.join("src/main.rs"))?;
    let output = Command::new("cargo")
        .current_dir(&client)
        .args(["run", "--offline"])
        .output()?;
    fs::write(client.join("run.stdout"), &output.stdout)?;
    fs::write(client.join("run.stderr"), &output.stderr)?;
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    assert!(
        output.status.success(),
        "independent client failed: {}",
        output.status
    );
    Ok(())
}
