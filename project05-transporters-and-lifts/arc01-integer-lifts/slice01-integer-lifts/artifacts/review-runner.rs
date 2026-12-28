//! Reusable Rust-only package review driver; all generated data stays beside it.

use std::{
    env,
    error::Error,
    ffi::OsStr,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::Instant,
};

type Result<T = ()> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn run(
    log: &mut fs::File,
    directory: &Path,
    rustup_home: &Path,
    target: &Path,
    program: &str,
    args: &[&str],
) -> Result<bool> {
    writeln!(
        log,
        "\nCOMMAND {program} {args:?}\nCWD {}\nRUSTUP_HOME {}\nCARGO_TARGET_DIR {}",
        directory.display(),
        rustup_home.display(),
        target.display()
    )?;
    log.flush()?;
    let start = Instant::now();
    let output = Command::new(program)
        .args(args)
        .current_dir(directory)
        .env("RUSTUP_HOME", rustup_home)
        .env("CARGO_TARGET_DIR", target)
        .env("CARGO_NET_OFFLINE", "true")
        .env("RUSTDOCFLAGS", "-D warnings")
        .output()?;
    log.write_all(&output.stdout)?;
    log.write_all(&output.stderr)?;
    writeln!(log, "EXIT {} ELAPSED {:?}", output.status, start.elapsed())?;
    log.flush()?;
    println!(
        "{} {program} {} ({:?})",
        if output.status.success() {
            "PASS"
        } else {
            "FAIL"
        },
        args.join(" "),
        start.elapsed()
    );
    Ok(output.status.success())
}

fn readme_triangle(package: &Path) -> Result<String> {
    let readme = fs::read_to_string(package.join("README.md"))?;
    let section = readme
        .split("## Carry an integer around a triangle")
        .nth(1)
        .ok_or("missing integer triangle README section")?;
    let block = section
        .split("```rust\n")
        .nth(1)
        .ok_or("missing integer triangle Rust block")?;
    Ok(block
        .split("```")
        .next()
        .ok_or("missing fence close")?
        .to_owned())
}

fn main_result() -> Result<bool> {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 4 {
        return Err("usage: review-runner UNPACKED_CRATE LABEL RUSTUP_HOME".into());
    }
    let package = fs::canonicalize(&args[1])?;
    let label = args[2].to_str().ok_or("label is not UTF-8")?;
    if label.is_empty() || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("label must contain only ASCII letters, numbers and hyphens".into());
    }
    let rustup_home = fs::canonicalize(&args[3])?;
    let root = env::current_exe()?
        .parent()
        .ok_or("missing runner parent")?
        .to_owned();
    let client = root.join(format!("client-{label}"));
    let target = root.join(format!("target-{label}"));
    fs::create_dir_all(client.join("src"))?;
    fs::copy(root.join("oracle.rs"), client.join("src/main.rs"))?;
    fs::copy(root.join("reference.rs"), client.join("src/reference.rs"))?;
    fs::write(client.join("src/readme.rs"), readme_triangle(&package)?)?;
    let manifest = format!(
        "[package]\nname = \"independent-integer-lift-oracle\"\nversion = \"0.0.0\"\nedition = \"2024\"\nrust-version = \"1.91.0\"\n\n[dependencies]\nmusic-comp-discrete-maths = {{ path = {:?} }}\n\n[[bin]]\nname = \"independent-oracle\"\npath = \"src/main.rs\"\n\n[[bin]]\nname = \"readme-triangle\"\npath = \"src/readme.rs\"\n",
        package.to_str().ok_or("package path is not UTF-8")?
    );
    fs::write(client.join("Cargo.toml"), manifest)?;
    if !client.join("Cargo.lock").exists() {
        fs::copy(package.join("Cargo.lock"), client.join("Cargo.lock"))?;
    }
    let mut log = fs::File::create(root.join(format!("{label}.log")))?;
    let mut success = true;
    for (program, command) in [
        ("rustc", vec!["--version", "--verbose"]),
        ("cargo", vec!["--version"]),
        ("cargo", vec!["fmt", "--all", "--", "--check"]),
        (
            "cargo",
            vec![
                "clippy",
                "--offline",
                "--locked",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ],
        ),
        (
            "cargo",
            vec!["test", "--offline", "--locked", "--all-features"],
        ),
        (
            "cargo",
            vec![
                "test",
                "--offline",
                "--locked",
                "--release",
                "--all-features",
            ],
        ),
        (
            "cargo",
            vec![
                "doc",
                "--offline",
                "--locked",
                "--no-deps",
                "--all-features",
            ],
        ),
        (
            "cargo",
            vec!["run", "--offline", "--locked", "--example", "four_returns"],
        ),
    ] {
        success &= run(&mut log, &package, &rustup_home, &target, program, &command)?;
    }
    // Establish only this fresh client's lock; preserve the candidate's pinned
    // dependency versions by seeding its supplied Cargo.lock above.
    success &= run(
        &mut log,
        &client,
        &rustup_home,
        &target,
        "cargo",
        &["check", "--offline", "--all-targets"],
    )?;
    for command in [
        vec![
            "clippy",
            "--offline",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        vec![
            "run",
            "--offline",
            "--locked",
            "--bin",
            "independent-oracle",
        ],
        vec![
            "run",
            "--offline",
            "--locked",
            "--release",
            "--bin",
            "independent-oracle",
        ],
        vec!["run", "--offline", "--locked", "--bin", "readme-triangle"],
        vec![
            "run",
            "--offline",
            "--locked",
            "--release",
            "--bin",
            "readme-triangle",
        ],
    ] {
        success &= run(&mut log, &client, &rustup_home, &target, "cargo", &command)?;
    }
    // Keep a simple source/manifest inventory beside execution logs.
    let mut inventory = Vec::new();
    inventory_files(&package, &package, &mut inventory)?;
    inventory.sort();
    fs::write(
        root.join(format!("{label}-inventory.txt")),
        inventory.join("\n") + "\n",
    )?;
    Ok(success)
}

fn inventory_files(root: &Path, directory: &Path, output: &mut Vec<String>) -> Result {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_name() == OsStr::new("target") {
            continue;
        }
        let path: PathBuf = entry.path();
        if entry.file_type()?.is_dir() {
            inventory_files(root, &path, output)?;
        } else {
            output.push(path.strip_prefix(root)?.display().to_string());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match main_result() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("review runner: {error}");
            ExitCode::FAILURE
        }
    }
}
