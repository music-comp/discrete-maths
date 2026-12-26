//! Reconcile child records and run both project clients from native and extracted packages.
//! Compile with Rust 2021 and keep bridge.rs and equivariance.rs next to the executable.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{} {e}", path.display()))
}
fn dirs(p: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(p)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir() && p.file_name().unwrap().to_str().unwrap().starts_with(prefix))
        .collect();
    v.sort();
    v
}
fn records(p: &Path, letter: char) {
    let arcs = dirs(p, "arc");
    assert_eq!(arcs.len(), 6);
    let mut total = 0;
    for (i, arc) in arcs.iter().enumerate() {
        let slices = dirs(arc, "slice");
        assert_eq!(slices.len(), 1);
        let mut counts = vec![];
        for (base, scale, plan) in [
            (arc, 'A', "arc-plan.md"),
            (&slices[0], 'S', "slice-plan.md"),
        ] {
            for file in [
                plan,
                "closing-report.md",
                "cdc-verification.md",
                "cdc-retrospective.md",
            ] {
                assert!(!read(&base.join(file)).trim().is_empty())
            }
            let list = read(&base.join("ledger.md"));
            let mut n = 0;
            for line in list
                .lines()
                .filter(|l| l.starts_with("| ") && !l.starts_with("| ID "))
            {
                let cols: Vec<_> = line.split('|').map(str::trim).collect();
                assert_eq!(cols.len(), 10, "{line}");
                n += 1;
                assert_eq!(cols[1], format!("{letter}{scale}{n:02}"));
                assert_eq!(cols[6], "done", "{line}");
                assert!(
                    cols[7].contains("closing-report.md")
                        && cols[7].contains("cdc-verification.md"),
                    "{line}"
                );
            }
            assert!(n > 0);
            counts.push(n);
            total += n;
        }
        assert!(slices[0].join("cc-prompt.md").is_file());
        println!(
            "{letter} arc {:02} complete. Arc and slice rows {counts:?}",
            i + 1
        );
    }
    println!("{letter} checked {total} child criteria");
}
fn main() {
    let [p, q, normal, stage]: [PathBuf; 4] = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    records(&p.join("project02-remaining-maths"), 'D');
    records(&q.join("project09-dyad-space-and-remaining-maths"), 'M');
    let native = normal.canonicalize().unwrap();
    let staged = stage.canonicalize().unwrap();
    let here = env::current_exe().unwrap().parent().unwrap().to_owned();
    for f in ["cli.out", "independent.out", "choices.out"] {
        assert!(
            fs::read(native.join(f)).unwrap() == fs::read(staged.join(f)).unwrap(),
            "{f}"
        );
    }
    for client in ["client", "cli"] {
        let tree = read(&staged.join(format!("{client}.tree")));
        let metadata = read(&staged.join(format!("{client}.json")));
        for id in [
            "music-comp-discrete-maths-0.1.0",
            "music-comp-mt-0.7.3",
            "music-comp-mt-cli-0.7.3",
        ] {
            if client == "client" && id.contains("cli-") {
                continue;
            }
            let root = staged.join("unpacked").join(id);
            assert!(
                tree.contains(root.to_str().unwrap())
                    && metadata.contains(root.join("Cargo.toml").to_str().unwrap())
            );
            let a = Command::new("tar")
                .arg("-tf")
                .arg(staged.join(format!("target/package/{id}.crate")))
                .output()
                .unwrap();
            assert!(a.status.success());
            let list = String::from_utf8(a.stdout).unwrap();
            assert!(
                list.contains("/Cargo.toml.orig")
                    && list.contains("/LICENSE")
                    && list.contains("/src/")
            );
            println!(
                "{client} uses {id} with {} archive members",
                list.lines().count()
            );
        }
        assert!(tree.contains("petgraph v0.8.3"));
    }
    for (work, client, target) in [
        (&native, "client", "target"),
        (&staged, "consumer", "client-target"),
    ] {
        let client = work.join(client);
        for bin in ["bridge", "equivariance"] {
            let dest = client.join(format!("src/bin/{bin}.rs"));
            fs::copy(here.join(format!("{bin}.rs")), dest).unwrap();
            let o = Command::new("cargo")
                .current_dir(&client)
                .args([
                    "run",
                    "--offline",
                    "--locked",
                    "--release",
                    "--quiet",
                    "--bin",
                    bin,
                ])
                .env("CARGO_HOME", work.join("home"))
                .env("CARGO_TARGET_DIR", work.join(target))
                .env("CARGO_INCREMENTAL", "0")
                .output()
                .unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
            let expected = fs::read(here.join(format!("{bin}.txt"))).unwrap();
            assert!(o.stdout == expected, "{bin} differs");
            println!("{}: {bin} {} bytes exact", client.display(), expected.len());
        }
    }
}
