use std::{env, error::Error, fs, path::Path, process::Command};
type R<T> = Result<T, Box<dyn Error>>;
fn run(c: &mut Command) -> R<Vec<u8>> {
    let result = c.output()?;
    if !result.status.success() {
        return Err(format!(
            "{c:?} {:?} {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    Ok(result.stdout)
}
fn source(repo: &str, file: &str) -> R<Vec<u8>> {
    run(Command::new("git").args(["-C", repo, "show", &format!("HEAD:{file}")]))
}
fn main() -> R<()> {
    let base = env::current_dir()?;
    let inherited = run(Command::new("git").args(["-C", "mt08", "show", "20c9f2a:LICENSE"]))?;
    let text = String::from_utf8(inherited)?;
    let notice = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for (dm, mt, num, v) in [
        ("dm01", "mt08", "0.1.0", "0.8.0"),
        ("dm02", "mt09", "0.2.0", "0.9.0"),
    ] {
        let lock = String::from_utf8(source(mt, "Cargo.lock")?)?;
        let mut library = String::new();
        for (repo, name, version, prefix) in [
            (dm, "music-comp-discrete-maths", num, ""),
            (mt, "music-comp-mt", v, "crates/mt/"),
            (mt, "music-comp-mt-cli", v, "crates/mt-cli/"),
        ] {
            let id = format!("{name}-{version}");
            let archive = format!("{id}.crate");
            let commit = String::from_utf8(run(Command::new("git").args([
                "-C",
                repo,
                "rev-parse",
                "HEAD",
            ]))?)?;
            run(Command::new("curl").args([
                "--retry",
                "3",
                "-fsSL",
                "-A",
                "music-comp-acceptance (https://github.com/music-comp/mt-rs)",
                &format!("https://static.crates.io/crates/{name}/{archive}"),
                "-o",
                &archive,
            ]))?;
            let checksum =
                String::from_utf8(run(Command::new("shasum").args(["-a", "256", &archive]))?)?;
            let sum = checksum.split_whitespace().next().ok_or("digest")?;
            let meta = run(Command::new("curl").args([
                "--retry",
                "3",
                "-fsSL",
                "-A",
                "music-comp-acceptance (https://github.com/music-comp/mt-rs)",
                &format!("https://crates.io/api/v1/crates/{name}/{version}"),
            ]))?;
            fs::write(format!("{id}.json"), meta)?;
            run(Command::new("jq").args([
                "-e",
                "--arg",
                "digest",
                sum,
                ".version.checksum==$digest and .version.yanked==false",
                &format!("{id}.json"),
            ]))?;
            run(Command::new("tar").args(["-xzf", &archive]))?;
            let root = base.join(&id);
            let git = fs::read_to_string(root.join(".cargo_vcs_info.json"))?;
            if !git.contains(commit.trim()) || git.contains("\"dirty\": true") {
                return Err(format!("{id} wrong VCS {git}").into());
            }
            for (path, dest) in [
                ("README.md", "README.md".to_owned()),
                ("LICENSE", format!("{prefix}LICENSE")),
                ("Cargo.toml.orig", format!("{prefix}Cargo.toml")),
            ] {
                assert_eq!(
                    fs::read(root.join(path))?,
                    source(repo, &dest)?,
                    "{id}/{path}"
                );
            }
            let license = fs::read_to_string(root.join("LICENSE"))?;
            if prefix.is_empty() {
                let attribution = fs::read_to_string(root.join("NOTICE.md"))?;
                assert_eq!(attribution.as_bytes(), source(repo, "NOTICE.md")?);
                assert!(
                    license.contains("2026 music-comp")
                        && attribution
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" ")
                            .contains(&notice)
                );
                assert!(lock.contains(sum));
            } else {
                assert_eq!(text, license);
                if name.ends_with("-cli") {
                    let shipped = fs::read_to_string(root.join("Cargo.lock"))?;
                    assert_eq!(library.len(), 64);
                    assert!(shipped.contains(&library));
                } else {
                    library = sum.to_owned();
                }
            }
            let files = String::from_utf8(run(Command::new("git").args([
                "-C",
                repo,
                "ls-tree",
                "-r",
                "--name-only",
                "HEAD",
            ]))?)?;
            let mut count = 0;
            for file in files
                .lines()
                .filter(|p| p.ends_with(".rs") && p.starts_with(prefix))
            {
                let rel = &file[prefix.len()..];
                if !root.join(rel).exists() {
                    return Err(format!("missing {file} in {id}").into());
                }
                if fs::read(root.join(rel))? != fs::read(Path::new(repo).join(file))? {
                    return Err(format!("{file} differs").into());
                }
                count += 1;
            }
            println!("{id} {} {sum} rust_files={count}, manifest, licence, README, registry and lock verified",commit.trim());
            if prefix.is_empty() {
                let client = base.join(format!("rhythm-{num}"));
                fs::create_dir_all(client.join("src"))?;
                fs::copy("rhythm.rs", client.join("src/main.rs"))?;
                fs::write(client.join("Cargo.toml"),format!("[package]\nname='rhythm'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nmusic-comp-discrete-maths={{path='{}'}}\n",root.display()))?;
                for tc in ["stable", "1.91.0"] {
                    let answer = run(Command::new("cargo")
                        .arg(format!("+{tc}"))
                        .args(["run", "--offline", "--quiet"])
                        .current_dir(&client)
                        .env("CARGO_TARGET_DIR", base.join(format!("rhythm-target-{tc}"))))?;
                    println!("{tc}: {}", String::from_utf8(answer)?.trim());
                }
            }
        }
    }
    Ok(())
}
