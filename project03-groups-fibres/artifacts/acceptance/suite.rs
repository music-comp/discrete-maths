//! Run the archived public clients, original MIDI comparisons and project clients.
//! See README.md. A fresh output directory is required on each run.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
const STUDIES: [(&str, &str); 5] = [
    ("two-ways-home", "study.rs"),
    ("where-is-one", "where-is-one.rs"),
    ("two-doors", "two-doors.rs"),
    ("the-hinge", "the-hinge.rs"),
    ("the-other-stair", "music/src/main.rs"),
];
fn main() {
    let paths: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [project, maths, mt, dir] = paths.as_slice() else {
        panic!("expected PROJECT PACKAGE MT_EXPORT OUT")
    };
    assert!(!dir.exists(), "use a fresh directory");
    let project = project.canonicalize().unwrap();
    let maths = maths.canonicalize().unwrap();
    let mt = mt.canonicalize().unwrap().join("crates/mt");
    let demo = maths.join("examples/four_returns");
    let bins = dir.join("src/bin");
    fs::create_dir_all(&bins).unwrap();
    let out = dir.canonicalize().unwrap();
    fs::write(
        out.join("Cargo.toml"),
        format!(
            r#"[package]
name="project03-replay"
version="0.0.0"
edition="2024"
publish=false
[dependencies]
petgraph={{version="=0.8.3",default-features=false,features=["std"]}}
music-comp-discrete-maths={{path={maths:?}}}
music-comp-mt={{path={mt:?}}}
midly={{version="=0.5.3",default-features=false,features=["std","strict"]}}
[patch.crates-io]
music-comp-discrete-maths={{path={maths:?}}}
"#
        ),
    )
    .unwrap();
    let sub = |dir: &Path, prefix: &str| {
        let paths: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|p| p.unwrap().path())
            .filter(|p| p.file_name().unwrap().to_str().unwrap().starts_with(prefix))
            .collect();
        assert_eq!(paths.len(), 1, "{prefix}");
        paths[0].clone()
    };
    let d = |i: usize, j: usize| {
        sub(
            &sub(&project, &format!("arc{i:02}-")),
            &format!("slice{j:02}-"),
        )
        .join("artifacts")
    };
    let a = project.join("artifacts/acceptance");
    let mut jobs = vec![];
    let mut add = |name: &str, file: PathBuf, input: Option<PathBuf>| {
        fs::copy(&file, bins.join(format!("{name}.rs"))).unwrap_or_else(|e| panic!("{file:?} {e}"));
        jobs.push((name.to_owned(), input));
    };
    for name in ["walk.txt", "catalogue.txt"] {
        let data = fs::read(d(6, 1).join(name)).unwrap();
        assert_eq!(data, fs::read(demo.join(name)).unwrap());
        fs::write(bins.join(name), data).unwrap();
    }
    for i in 1..=4 {
        for name in ["catalogue", "arc-probe", "independent"] {
            if i == 1 && name == "independent" {
                continue;
            }
            add(
                &format!("a{i}-{name}"),
                d(i, 1).join(format!("{name}.rs")),
                None,
            );
        }
    }
    for j in 1..=2 {
        add(
            &format!("a5-catalogue{j}"),
            d(5, j).join(format!("catalogue{j}.rs")),
            None,
        );
        add(
            &format!("a5-independent{j}"),
            d(5, j).join("independent.rs"),
            None,
        );
    }
    add("a5-probe", d(5, 2).join("arc-probe.rs"), None);
    add("a6-independent", d(6, 1).join("independent.rs"), None);
    add("a6-search", d(6, 1).join("search.rs"), None);
    add("a6-count", d(6, 2).join("count.rs"), None);
    add(
        "a6-probe",
        d(6, 2).join("arc-probe.rs"),
        Some(demo.join("catalogue.txt")),
    );
    for (i, (name, file)) in STUDIES.iter().enumerate() {
        let input = match i {
            2 => Some(out.join("a4-catalogue.log")),
            4 => Some(out.join("a6-search.log")),
            _ => None,
        };
        add(name, d(i + 2, if i == 3 { 2 } else { 1 }).join(file), input);
    }
    if !cfg!(archive_only) {
        add("graph-gap", a.join("graph-gap.rs"), None);
        add("composition", a.join("composition.rs"), Some(demo.clone()));
        add("confluence", a.join("confluence.rs"), Some(demo.clone()));
    }
    let cargo = |args: &[&str]| {
        let mut c = Command::new("cargo");
        c.current_dir(&out)
            .env("CARGO_NET_OFFLINE", "true")
            .args(args);
        c
    };
    assert!(cargo(&["generate-lockfile"]).status().unwrap().success());
    let lock = fs::read_to_string(out.join("Cargo.lock")).unwrap();
    assert_eq!(
        lock.matches("name = \"music-comp-discrete-maths\"").count(),
        1
    );
    assert!(
        cargo(&["tree", "--locked", "-i", "music-comp-discrete-maths"])
            .status()
            .unwrap()
            .success()
    );
    fs::create_dir_all(out.join("tests")).unwrap();
    fs::copy(d(1, 1).join("independent.rs"), out.join("tests/groups.rs")).unwrap();
    assert!(
        cargo(&["test", "--locked", "--test", "groups"])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        cargo(&["build", "--locked", "--bins"])
            .status()
            .unwrap()
            .success()
    );
    for (name, arg) in &jobs {
        let log = out.join(format!("{name}.log"));
        let mut c = cargo(&["run", "--locked", "--quiet", "--bin", name]);
        if let Some(path) = arg {
            c.arg("--").arg(path);
        }
        let status = c
            .stdout(Stdio::from(fs::File::create(&log).unwrap()))
            .status()
            .unwrap();
        let result = fs::read_to_string(log).unwrap();
        assert!(status.success(), "{name}: {result}");
        println!("{name} PASS\n{result}");
    }
    for (i, (name, _)) in STUDIES.iter().enumerate() {
        let file = format!("{name}.mid");
        let expected = match i {
            3 => d(5, 2),
            4 => d(6, 1).join("music"),
            _ => d(i + 2, 1),
        };
        assert_eq!(
            fs::read(out.join(&file)).unwrap(),
            fs::read(expected.join(&file)).unwrap(),
            "{name}"
        );
    }
    if !cfg!(archive_only) {
        assert_eq!(
            fs::read(out.join("confluence.mid")).unwrap(),
            fs::read(a.join("confluence.mid")).unwrap()
        );
    }
    println!(
        "Six group tests and {} clients passed, all MIDI files match",
        jobs.len()
    );
}
