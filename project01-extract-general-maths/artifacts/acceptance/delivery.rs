use std::{env, process::Command};
fn go(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{cmd:?} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
fn main() {
    let root = env::current_dir().unwrap();
    for (repo, path, version, ids) in [
        (
            "discrete-maths",
            "dm01",
            "0.1.0",
            [52030992699u64, 51995954749],
        ),
        ("mt-rs", "mt08", "0.8.0", [52030999253, 52029920567]),
        (
            "discrete-maths",
            "dm02",
            "0.2.0",
            [52595890502, 52595646606],
        ),
        ("mt-rs", "mt09", "0.9.0", [52598477865, 52597701135]),
    ] {
        let hash = go(Command::new("git").args(["-C", path, "rev-parse", "HEAD"]));
        println!("{repo} {version} {}", hash.trim());
        let sources = go(Command::new("cargo")
            .args([
                "tree",
                "--locked",
                "--prefix",
                "none",
                "--workspace",
                "--all-features",
            ])
            .current_dir(path));
        for line in sources.lines().filter(|l| l.starts_with("music-comp-")) {
            println!("{line}");
        }
        let meta = go(Command::new("cargo")
            .args([
                "metadata",
                "--locked",
                "--format-version",
                "1",
                "--all-features",
            ])
            .current_dir(path));
        let file = format!("{path}.json");
        std::fs::write(&file, meta).unwrap();
        let rows=go(Command::new("jq").args(["-r",r#".packages[]|select(.name|startswith("music-comp-"))|[.name,.version,(.source//"workspace"),.manifest_path]|@tsv"#,&file]));
        assert_eq!(rows.lines().count(), if repo == "mt-rs" { 3 } else { 1 });
        for line in rows.lines() {
            let cols: Vec<_> = line.split('\t').collect();
            if repo == "mt-rs" && cols[0] == "music-comp-discrete-maths" {
                assert_eq!(cols[1], if path == "mt08" { "0.1.0" } else { "0.2.0" });
                assert_eq!(
                    cols[2],
                    "registry+https://github.com/rust-lang/crates.io-index"
                );
                assert!(cols[3].contains("/registry/src/"));
            } else {
                assert_eq!(cols[1], version);
                assert_eq!(cols[2], "workspace");
                assert!(std::path::Path::new(cols[3]).starts_with(root.join(path)));
            }
            println!("{line}");
        }
        if repo == "mt-rs" {
            let bin = root.join(format!("install{}/bin/mt", &path[2..]));
            assert_eq!(
                go(Command::new(&bin).arg("--version")).trim(),
                format!("mt {version}")
            );
            print!(
                "{}",
                go(Command::new(&bin).args(["oth", "identify", "D3", "A3", "G4", "C5"]))
            );
            if version == "0.9.0" {
                print!(
                    "{}",
                    go(Command::new(bin).args(["harmonics", "A2", "--max-partial", "7"]))
                );
            }
        }
        for id in ids {
            let url = format!("repos/music-comp/{repo}/actions/runs/{id}");
            let run = go(Command::new("gh").args([
                "api",
                &url,
                "--jq",
                "[.html_url,.head_branch,.head_sha,.conclusion,.event]|@tsv",
            ]));
            print!("{run}");
            assert!(run.contains(hash.trim()) && run.contains("success"));
            let jobs = go(Command::new("gh").args([
                "api",
                &format!("{url}/jobs"),
                "--jq",
                ".jobs[]|[.name,.conclusion]|@tsv",
            ]));
            print!("{jobs}");
            assert!(jobs.contains("success") && !jobs.contains("failure"));
        }
    }
}
