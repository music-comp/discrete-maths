use std::{error::Error, fs, path::Path, process::Command};
fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::current_dir()?;
    let mut failed = 0;
    for (dir, tag) in [
        ("dm01", "0.1.0"),
        ("mt08", "0.8.0"),
        ("dm02", "0.2.0"),
        ("mt09", "0.9.0"),
    ] {
        let repo = Path::new(dir);
        let git = |arg: &str| {
            Command::new("git")
                .args(["rev-parse", arg])
                .current_dir(repo)
                .output()
        };
        let id = git("HEAD")?;
        assert!(id.status.success());
        assert_eq!(id.stdout, git(&format!("{tag}^{{commit}}"))?.stdout);
        println!("{} {}", dir, String::from_utf8_lossy(&id.stdout).trim());
        for tc in ["stable", "1.91.0"] {
            let run = |tool: &str, args: &str, label: &str| -> Result<usize, Box<dyn Error>> {
                let mut cmd = Command::new(tool);
                cmd.env("RUSTUP_TOOLCHAIN", tc)
                    .env("CARGO_TARGET_DIR", root.join(format!("matrix-{tc}")))
                    .env("CARGO_BUILD_JOBS", "4")
                    .env("RUSTDOCFLAGS", "-Dwarnings")
                    .args(args.split_whitespace())
                    .current_dir(repo);
                let out = cmd.output()?;
                let log = format!("{dir}-{tc}-{label}.log");
                fs::write(&log, [&out.stdout[..], &out.stderr[..]].concat())?;
                let mut passed = 0;
                let mut ignored = 0;
                for line in String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .filter(|l| l.starts_with("test result: ok."))
                {
                    let cols: Vec<_> = line.split_whitespace().collect();
                    passed += cols[3].parse::<usize>()?;
                    ignored += cols[7].parse::<usize>()?;
                }
                println!("{log} {} {passed} passed {ignored} ignored", out.status);
                Ok(usize::from(!out.status.success()))
            };
            if dir.starts_with("dm") {
                for (args, name) in [
                    ("fmt --all -- --check", "fmt"),
                    (
                        "clippy --locked --all-targets --all-features -- -D warnings",
                        "lint",
                    ),
                    ("doc --locked --no-deps --all-features", "doc"),
                    ("test --locked --all-features", "tests"),
                    ("package --locked", "package"),
                ] {
                    failed += run("cargo", args, name)?;
                }
            } else {
                failed += run(
                    "cargo",
                    "test --locked --workspace --all-features",
                    "workspace",
                )?;
                for feature in ["default", "midi", "serde", "midi,serde"] {
                    let options = if feature == "default" {
                        String::new()
                    } else {
                        format!(" --no-default-features --features {feature}")
                    };
                    failed += run(
                        "cargo",
                        &format!("test --locked -p music-comp-mt{options}"),
                        feature,
                    )?;
                }
                if tc == "stable" {
                    for name in ["lint", "docs"] {
                        failed += run("make", name, name)?;
                    }
                }
                failed += run("make", "package-check", "package")?;
            }
        }
    }
    if failed > 0 {
        return Err(format!("{failed} failed checks").into());
    }
    Ok(())
}
