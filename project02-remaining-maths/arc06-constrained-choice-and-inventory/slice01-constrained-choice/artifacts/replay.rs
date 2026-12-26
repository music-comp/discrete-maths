//! Run with rustc --edition 2021. Uses only the standard library and installed tools.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn read(p: impl AsRef<Path>) -> String {
    fs::read_to_string(p.as_ref()).unwrap_or_else(|e| panic!("{} {e}", p.as_ref().display()))
}
fn write(p: impl AsRef<Path>, s: impl AsRef<[u8]>) {
    fs::write(p, s).unwrap()
}
fn check(c: &mut Command) {
    eprintln!("{c:?}");
    assert!(c.status().unwrap().success(), "{c:?}")
}
fn output(c: &mut Command) -> Vec<u8> {
    let o = c.output().unwrap();
    assert!(
        o.status.success(),
        "{c:?} {}",
        String::from_utf8_lossy(&o.stderr)
    );
    o.stdout
}
fn same(a: impl AsRef<Path>, b: impl AsRef<Path>) {
    let (a, b) = (a.as_ref(), b.as_ref());
    let x = fs::read(a).unwrap();
    let y = fs::read(b).unwrap();
    assert!(
        x == y,
        "{} vs {} first difference {:?}",
        a.display(),
        b.display(),
        x.iter().zip(&y).position(|(i, j)| i != j)
    )
}
fn export(repo: &Path, rev: &str, dir: &Path) {
    assert_eq!(rev.len(), 40);
    assert!(rev.bytes().all(|b| b.is_ascii_hexdigit()));
    let data = output(
        Command::new("git")
            .current_dir(repo)
            .args(["archive", "--format=tar", rev]),
    );
    let file = dir.with_extension("tar");
    write(&file, data);
    fs::create_dir(dir).unwrap();
    check(Command::new("tar").arg("-xf").arg(file).arg("-C").arg(dir))
}
fn cargo(dir: &Path, args: &str) -> Command {
    let mut c = Command::new("cargo");
    c.current_dir(dir).args(args.split_whitespace());
    c
}
fn private(work: &Path) {
    fs::create_dir_all(work.join("home/registry")).unwrap();
    let src = PathBuf::from(env::var_os("HOME").unwrap()).join(".cargo/registry");
    if env::var_os("REPLAY_ONLINE").is_none() {
        check(
            Command::new("cp")
                .arg("-R")
                .arg(src.join("index"))
                .arg(src.join("cache"))
                .arg(work.join("home/registry")),
        );
        env::set_var("CARGO_NET_OFFLINE", "true");
    }
    env::set_var("CARGO_HOME", work.join("home"));
    env::set_var("CARGO_TARGET_DIR", work.join("target"));
    env::set_var("CARGO_INCREMENTAL", "0");
    env::set_var("CARGO_PROFILE_TEST_DEBUG", "0");
    env::set_var("RUST_TEST_THREADS", "4");
}
fn patch(work: &Path, d: &Path, m: Option<&Path>) {
    let mut s = format!("[patch.crates-io]\nmusic-comp-discrete-maths = {{ path = {d:?} }}\n");
    if let Some(mt) = m {
        s += &format!("music-comp-mt = {{ path = {mt:?} }}\n");
    }
    write(work.join("home/config.toml"), s)
}
fn cli(work: &Path, exe: &Path, name: &str) {
    let mut log = vec![];
    for args in [
        "oth identify G C B E",
        "oth identify C G D A",
        "oth identify --dyads C G D A",
        "oth identify --dyads E B C G",
        "scale C Ionian",
        "chord C# Dominant_Eleventh",
    ] {
        let mut c = Command::new(exe);
        c.current_dir(work)
            .args(args.split_whitespace().map(|a| a.replace('_', " ")));
        log.extend(output(&mut c));
    }
    write(work.join(name), log);
}
fn probes(work: &Path, here: &Path, p: &Path, q: &Path, d: &Path, m: &Path, base: bool) {
    let project = p.join("project02-remaining-maths");
    let prev = q.join("project08-discrete-maths-migration");
    let audit = prev.join("arc07-full-fixes-pass/slice01-audit-and-repair/artifacts");
    let s1 = project.join("arc01-dyad-compatibility/slice01-common-neighbours/artifacts");
    let s2 = project.join("arc02-held-dyad-paths/slice01-induced-paths/artifacts");
    let s3 = project.join("arc03-dyadic-reading-frames/slice01-ordered-evidence/artifacts");
    let s4 = project.join("arc04-finite-actions/slice01-transformations/artifacts");
    let s5 = project.join("arc05-traversals-and-register/slice01-geometry/artifacts");
    let walk = p.join("artifacts/four-returns");
    let home = work.join("client");
    let bins = home.join("src/bin");
    fs::create_dir_all(&bins).unwrap();
    write(
        home.join("Cargo.toml"),
        format!(
            r#"[package]
name = "arc06-client"
version = "0.1.0"
edition = "2021"
[dependencies]
music-comp-discrete-maths = {{path = {d:?}}}
music-comp-mt = {{path = {m:?}}}
"#
        ),
    );
    let mut cases=vec![
 ("choices",here.join("compare.rs")),("pivots",here.join("pivots.rs")),
 ("walk",walk.join("transport.rs")),
 ("orders",prev.join("arc01-cyclic-baseline/slice02-dyad-integration/artifacts/compare-dyads.rs")),
 ("dyad_graph",project.join("artifacts/dyad-graph.rs")),("fixed_dyad",project.join("artifacts/fixed-dyad.rs")),("frames",project.join("artifacts/reading-frames.rs")),
 ("legacy",s1.join("legacy-baseline.rs")),("composition",s1.join("compose.rs")),("catalogue",s1.join("public-check.rs")),("graphs",s1.join("graph-check.rs")),
 ("held",s2.join("held.rs")),("symmetry",s2.join("symmetry.rs")),("held_check",s2.join("oracle.rs")),
 ("exercise",s3.join("exercise.rs")),("frame_check",s3.join("oracle.rs")),
 ("actions",s4.join("actions.rs")),("actions_check",s4.join("oracle.rs")),("actions_compare",s4.join("compare.rs")),
 ("geometry",s5.join("geometry.rs")),("geometry_check",s5.join("oracle.rs")),("geometry_compare",s5.join("compare.rs")),("diagnostics",s5.join("errors.rs")),
 ("register",s5.join("../../artifacts/composition.rs")),
 ("voices",prev.join("arc02-coordinates-and-intervals/slice03-harmonizer-and-composition/artifacts/voices.rs")),
 ("stacks",prev.join("arc04-ordered-stacks-and-voicings/slice01-stack-identities/artifacts/stack-check.rs")),
 ("all_voices",prev.join("arc04-ordered-stacks-and-voicings/slice02-physical-voices/artifacts/all-voices.rs")),
 ("music",audit.join("music6.rs")),("music_check",audit.join("musical-oracle.rs")),("graph_proof",audit.join("graph-proof.rs"))];
    if !base {
        cases.push(("independent", here.join("oracle.rs")));
    }
    for (name, path) in &cases {
        assert!(path.is_file(), "{}", path.display());
        fs::copy(path, bins.join(format!("{name}.rs"))).unwrap();
    }
    check(&mut cargo(&home, "generate-lockfile"));
    check(&mut cargo(&home, "build --bins --release --locked"));
    for (name, _) in cases {
        let ans = output(Command::new(work.join("target/release").join(name)).current_dir(work));
        println!(
            "{name} {} bytes, {} lines",
            ans.len(),
            ans.iter().filter(|&&b| b == 10).count()
        );
        write(work.join(format!("{name}.out")), ans);
    }
    for (name, file) in [
        ("dyad_graph", "expected"),
        ("fixed_dyad", "fixed-dyad"),
        ("frames", "reading-frames"),
    ] {
        same(
            work.join(format!("{name}.out")),
            project.join(format!("artifacts/{file}.txt")),
        );
    }
    same(work.join("walk.out"), walk.join("walk.txt"));
}
fn suite(dir: &Path, args: &str) {
    let text = String::from_utf8(output(&mut cargo(dir, args))).unwrap();
    let count: usize = text
        .lines()
        .filter_map(|l| l.strip_prefix("test result: ok. "))
        .map(|s| {
            s.split_whitespace()
                .next()
                .unwrap()
                .parse::<usize>()
                .unwrap()
        })
        .sum();
    assert!(count > 0, "no tests for {args}");
    println!(
        "{} {args} => {count}",
        dir.file_name().unwrap().to_string_lossy()
    );
    write(
        dir.parent().unwrap().join(format!(
            "{}-{}.log",
            dir.file_name().unwrap().to_string_lossy(),
            args.replace(' ', "_")
        )),
        text,
    );
}
fn matrix(w: &Path, d: &Path, m: &Path, coverage: bool) {
    let cov = "llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90";
    for path in [d, m] {
        if path == m {
            patch(w, d, None);
        }
        check(&mut cargo(path, "fmt --all -- --check"));
        check(&mut cargo(
            path,
            "clippy --workspace --all-targets --all-features --locked -- -D warnings",
        ));
        check(
            cargo(path, "doc --locked --workspace --no-deps --all-features")
                .env("RUSTDOCFLAGS", "-D warnings"),
        );
        if path == d {
            suite(d, "test --locked --all-features");
            suite(d, "test --locked --release --tests");
            check(&mut cargo(d, "package --locked"));
        } else {
            for flags in [
                "--workspace",
                "-p music-comp-mt --no-default-features",
                "-p music-comp-mt --no-default-features --features midi",
                "-p music-comp-mt --no-default-features --features serde",
                "-p music-comp-mt --all-features",
            ] {
                check(&mut cargo(
                    m,
                    &format!("clippy --all-targets --locked {flags} -- -D warnings"),
                ));
            }
            suite(m, "test --locked --workspace --all-features");
            for flags in [
                "",
                "--no-default-features",
                "--no-default-features --features midi",
                "--no-default-features --features serde",
                "--no-default-features --features midi,serde",
            ] {
                suite(m, &format!("test --locked -p music-comp-mt {flags}"));
            }
            suite(m, "test --locked --workspace --examples --all-features");
        }
        if coverage {
            let target = w.join(if path == d {
                "provider-coverage"
            } else {
                "workspace-coverage"
            });
            check(cargo(path, cov).env("CARGO_TARGET_DIR", target));
        }
    }
}
fn files(path: &Path) -> Vec<PathBuf> {
    let mut items = Vec::new();
    for ent in fs::read_dir(path).unwrap() {
        let p = ent.unwrap().path();
        if p.is_file() {
            items.push(p)
        } else if p.is_dir() {
            items.extend(files(&p))
        }
    }
    items.sort();
    items
}
fn staged(w: &Path, d: &Path, m: &Path, here: &Path) {
    let workspace = m.join("Cargo.toml");
    let leaf = m.join("crates/mt/Cargo.toml");
    check(Command::new("cp").arg("-R").arg(d).arg(m.join("dm")));
    let manifest = read(&workspace);
    let dep = read(&leaf);
    assert_eq!(manifest.matches("\"crates/mt-cli\"").count(), 1);
    assert_eq!(
        dep.matches("music-comp-discrete-maths = \"0.1.0\"").count(),
        1
    );
    write(
        &workspace,
        manifest.replace("\"crates/mt-cli\"", "\"crates/mt-cli\", \"dm\""),
    );
    write(
        &leaf,
        dep.replace(
            "music-comp-discrete-maths = \"0.1.0\"",
            "music-comp-discrete-maths = {version=\"0.1.0\", path=\"../../dm\"}",
        ),
    );
    check(&mut cargo(m, "package --workspace --all-features --locked"));
    let packages = w.join("target/package");
    let out = w.join("unpacked");
    fs::create_dir(&out).unwrap();
    let mut extracted = vec![];
    for (id, src) in [
        ("music-comp-discrete-maths-0.1.0", m.join("dm")),
        ("music-comp-mt-0.7.3", m.join("crates/mt")),
        ("music-comp-mt-cli-0.7.3", m.join("crates/mt-cli")),
    ] {
        let crate_file = packages.join(format!("{id}.crate"));
        check(
            Command::new("tar")
                .arg("-xf")
                .arg(&crate_file)
                .arg("-C")
                .arg(&out),
        );
        let dir = out.join(id);
        let mut matched = 0;
        for p in files(&dir) {
            let rel = p.strip_prefix(&dir).unwrap().to_str().unwrap();
            if matches!(rel, "Cargo.lock" | "Cargo.toml" | ".cargo_vcs_info.json") {
                continue;
            }
            let mut source = src.join(if rel == "Cargo.toml.orig" {
                "Cargo.toml"
            } else {
                rel
            });
            if matches!(rel, "LICENSE" | "README.md") && !source.exists() {
                source = m.join(rel);
            }
            same(&p, source);
            matched += 1;
        }
        for f in files(&src.join("src")) {
            same(dir.join(f.strip_prefix(&src).unwrap()), &f);
        }
        assert!(dir.join("LICENSE").exists());
        assert!(read(dir.join("Cargo.toml")).contains("license = \"MIT\""));
        println!("Extracted {id}, {matched} matching files");
        extracted.push(dir);
    }
    let [dm, mt, cli_dir]: [PathBuf; 3] = extracted.try_into().unwrap();
    assert!(dm.join("NOTICE.md").is_file());
    patch(w, &dm, Some(&mt));
    env::set_var("CARGO_TARGET_DIR", w.join("client-target"));
    let client = w.join("consumer");
    fs::create_dir_all(client.join("src/bin")).unwrap();
    write(client.join("Cargo.toml"),format!("[package]\nname=\"choice-consumer\"\nversion=\"0.0.0\"\nedition=\"2021\"\n[dependencies]\nmusic-comp-discrete-maths={{path={dm:?}}}\nmusic-comp-mt={{path={mt:?}}}\n"));
    for name in ["compare", "oracle"] {
        fs::copy(
            here.join(format!("{name}.rs")),
            client.join(format!("src/bin/{name}.rs")),
        )
        .unwrap();
    }
    for (dir, tag) in [(&client, "client"), (&cli_dir, "cli")] {
        let metadata = output(&mut cargo(dir, "metadata --format-version 1"));
        let text = std::str::from_utf8(&metadata).unwrap();
        for dep in [&dm, &mt] {
            assert!(text.contains(dep.join("Cargo.toml").to_str().unwrap()));
        }
        write(w.join(format!("{tag}.json")), metadata);
        let tree = output(&mut cargo(dir, "tree --locked --edges normal"));
        write(w.join(format!("{tag}.tree")), tree);
        check(&mut cargo(dir, "build --release --locked --bins"));
    }
    let target = w.join("client-target/release");
    cli(w, &target.join("mt"), "cli.out");
    for name in ["compare", "oracle"] {
        let result = output(Command::new(target.join(name)).current_dir(w));
        write(
            w.join(if name == "compare" {
                "choices.out"
            } else {
                "independent.out"
            }),
            result,
        );
    }
    println!("Extracted consumer and CLI passed");
}
fn main() {
    let [mode, provider, ds, adopter, ms, dp, mp, dest]: [String; 8] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .expect("mode dm dsha mt msha dm-planning mt-planning new-directory");
    let here = env::current_exe().unwrap().parent().unwrap().to_owned();
    let work = Path::new(&dest);
    assert!(!work.exists());
    fs::create_dir(work).unwrap();
    let work = work.canonicalize().unwrap();
    let (p, q) = (Path::new(&dp), Path::new(&mp));
    let (d, m) = (work.join("dm"), work.join("mt"));
    export(Path::new(&provider), &ds, &d);
    export(Path::new(&adopter), &ms, &m);
    println!("{mode} {} {ds} {ms}", work.display());
    assert!(read(m.join(".github/actions/discrete-maths/action.yml")).contains(&ds));
    private(&work);
    check(Command::new("rustc").arg("-V"));
    match mode.as_str() {
        "matrix" => matrix(&work, &d, &m, env::var_os("COVERAGE").is_some()),
        "staged" => staged(&work, &d, &m, &here),
        "baseline" | "candidate" => {
            patch(&work, &d, None);
            check(&mut cargo(&m, "build --locked --workspace --release"));
            cli(&work, &work.join("target/release/mt"), "cli.out");
            probes(
                &work,
                &here,
                p,
                q,
                &d,
                &m.join("crates/mt"),
                mode == "baseline",
            );
        }
        _ => panic!("unknown mode"),
    }
    println!("{mode} passed");
}
