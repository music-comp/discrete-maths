//! Rust-only package replay. Run with a fresh absolute output directory.
//! Both inputs must be clean Git worktrees or local clones at the intended pins.
//! Usage: replay DIR provider DM_SOURCE [PROBE] | replay DIR consumer MT_SOURCE UNPACKED_DM [PROBE]
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn run(cmd: &mut Command) {
    println!("RUN {cmd:?}");
    assert!(cmd.status().unwrap().success(), "{cmd:?}");
}
fn git(src: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(src)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}
fn main() {
    let a: Vec<_> = env::args().collect();
    let out = PathBuf::from(&a[1]);
    assert!(out.is_absolute() && !out.exists());
    let source = Path::new(&a[3]).canonicalize().unwrap();
    let provider = match a[2].as_str() {
        "provider" => true,
        "consumer" => false,
        _ => panic!("mode"),
    };
    // Both rustup homes can contain stable. Verify the effective programs
    // from the source directory and require the same explicit selector in all children.
    let channel = env::var("RUSTUP_TOOLCHAIN").expect("set RUSTUP_TOOLCHAIN=stable or =1.91.0");
    for tool in ["cargo", "rustc"] {
        let result = Command::new(tool)
            .current_dir(&source)
            .arg("--version")
            .output()
            .unwrap();
        assert!(result.status.success());
        let version = String::from_utf8(result.stdout).unwrap();
        println!("effective {channel}: {}", version.trim_end());
        if channel == "1.91.0" || channel.starts_with("1.91.0-") {
            assert_eq!(version.split_whitespace().nth(1), Some("1.91.0"));
        } else {
            assert!(
                channel == "stable" || channel.starts_with("stable-"),
                "unexpected selector {channel}"
            );
            assert!(!version.starts_with(&format!("{tool} 1.91.0 ")));
        }
    }
    let pin = git(&source, &["rev-parse", "HEAD"]);
    println!(
        "source {pin}, tree {}",
        git(&source, &["rev-parse", "HEAD^{tree}"])
    );
    assert_eq!(git(&source, &["status", "--porcelain"]), "");
    fs::create_dir_all(&out).unwrap();
    let src = out.join("source");
    run(Command::new("git")
        .args(["clone", "--quiet", "--no-hardlinks", "--no-checkout"])
        .arg(&source)
        .arg(&src));
    run(Command::new("git")
        .current_dir(&src)
        .args(["checkout", "--quiet", "--detach", &pin]));
    let dist = out.join("dist");
    fs::create_dir(&dist).unwrap();
    let dm = if provider {
        dist.join("music-comp-discrete-maths-0.1.0")
    } else {
        Path::new(&a[4]).canonicalize().unwrap()
    };
    let mt = dist.join("music-comp-mt-0.8.0");
    let cli = dist.join("music-comp-mt-cli-0.8.0");
    if !provider {
        fs::create_dir(out.join(".cargo")).unwrap();
        fs::write(
            out.join(".cargo/config.toml"),
            format!("[patch.crates-io]\nmusic-comp-discrete-maths={{path={dm:?}}}\n"),
        )
        .unwrap();
    }
    let cargo = |dir: &Path, line: &str, patch: bool| {
        let mut c = Command::new("cargo");
        c.current_dir(dir)
            .env("CARGO_TARGET_DIR", out.join("target"))
            .env("CARGO_NET_OFFLINE", "true")
            .env("RUSTDOCFLAGS", "-D warnings");
        if !provider {
            c.args([
                "--config",
                &format!("patch.crates-io.music-comp-discrete-maths.path={dm:?}"),
            ]);
            if patch {
                c.args([
                    "--config",
                    &format!("patch.crates-io.music-comp-mt.path={mt:?}"),
                ]);
            }
        }
        c.args(line.split_whitespace());
        if line.starts_with("metadata") {
            let result = c.output().unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            let json = String::from_utf8(result.stdout).unwrap();
            let meta: serde_json::Value = serde_json::from_str(&json).unwrap();
            let packages = meta["packages"].as_array().unwrap();
            let assert_path = |name: &str, root: &Path| {
                let selected: Vec<_> = packages.iter().filter(|p| p["name"] == name).collect();
                assert_eq!(selected.len(), 1);
                assert!(selected[0]["source"].is_null());
                assert_eq!(
                    selected[0]["manifest_path"],
                    root.join("Cargo.toml").to_str().unwrap()
                );
            };
            assert_path("music-comp-discrete-maths", &dm);
            if patch {
                assert_path("music-comp-mt", &mt);
            }

            let file = if patch {
                "installed.json"
            } else {
                "source.json"
            };
            fs::write(out.join(file), json).unwrap();
            println!("metadata verified for {file}");
        } else {
            run(&mut c);
        }
    };
    cargo(&src, "--version", false);
    if !provider {
        cargo(&src, "tree -i music-comp-discrete-maths", false);
        cargo(&src, "metadata --locked --format-version 1", false);
    }
    cargo(&src, "fmt --all -- --check", false);
    cargo(
        &src,
        "clippy --locked --workspace --all-targets --all-features -- -D warnings",
        false,
    );
    cargo(&src, "test --locked --workspace --all-features", false);
    cargo(
        &src,
        "test --locked --release --workspace --all-features",
        false,
    );
    cargo(
        &src,
        "doc --locked --workspace --no-deps --all-features",
        false,
    );
    if !provider {
        for flags in ["", " --features midi", " --features serde"] {
            cargo(
                &src,
                &format!("test --locked -p music-comp-mt --lib --no-default-features{flags}"),
                false,
            );
        }
    }
    let packages = if provider { vec![&dm] } else { vec![&mt, &cli] };
    if provider {
        cargo(&src, "package --locked --list", false);
        cargo(&src, "package --locked", false);
    } else {
        // Cargo rewrote the disposable lockfile for the unpublished dependency.
        cargo(
            &src,
            "package --allow-dirty --no-verify -p music-comp-mt -p music-comp-mt-cli",
            false,
        );
    }
    for pkg in packages {
        let archive = out.join("target/package").join(format!(
            "{}.crate",
            pkg.file_name().unwrap().to_str().unwrap()
        ));
        run(Command::new("shasum").args(["-a", "256"]).arg(&archive));
        run(Command::new("tar")
            .arg("-xf")
            .arg(&archive)
            .arg("-C")
            .arg(&dist));
        let root = if provider {
            src.clone()
        } else if pkg == &mt {
            src.join("crates/mt")
        } else {
            src.join("crates/mt-cli")
        };
        for file in git(
            &src,
            &["ls-files", "--", &format!("{}/src", root.display())],
        )
        .lines()
        {
            let rel = Path::new(file)
                .strip_prefix(root.strip_prefix(&src).unwrap())
                .unwrap();
            assert_eq!(
                fs::read(src.join(file)).unwrap(),
                fs::read(pkg.join(rel)).unwrap(),
                "{file}"
            );
        }
        assert_eq!(
            fs::read(src.join("README.md")).unwrap(),
            fs::read(pkg.join("README.md")).unwrap()
        );
    }
    if provider {
        cargo(&dm, "build --locked", false);
    } else {
        cargo(&cli, "tree -i music-comp-discrete-maths", true);
        cargo(&cli, "metadata --locked --format-version 1", true);
        cargo(
            &cli,
            &format!(
                "install --locked --path . --root {}",
                out.join("installed").display()
            ),
            true,
        );
        run(Command::new(out.join("installed/bin/mt")).arg("--help"));
    }
    let client = out.join("client");
    fs::create_dir_all(client.join("src")).unwrap();
    let name = if provider {
        "music-comp-discrete-maths"
    } else {
        "music-comp-mt"
    };
    let target = if provider { &dm } else { &mt };
    let extras = if provider {
        ""
    } else {
        ", features=[\"midi\",\"serde\"]"
    };
    fs::write(client.join("Cargo.toml"),format!("[package]\nname=\"probe\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[dependencies]\n{name}={{path={target:?}{extras}}}\n")).unwrap();
    fs::copy(target.join("README.md"), client.join("README.md")).unwrap();
    fs::write(
        client.join("src/lib.rs"),
        "#![doc = include_str!(\"../README.md\")]\n",
    )
    .unwrap();
    cargo(&client, "generate-lockfile", false);
    cargo(&client, "tree --locked", false);
    cargo(&client, "test --doc --locked", false);
    if let Some(probe) = a.get(if provider { 4 } else { 5 }) {
        fs::copy(probe, client.join("src/main.rs")).unwrap();
        cargo(&client, "run --locked", false);
    }
    println!("OK {} {pin}", a[2]);
}
