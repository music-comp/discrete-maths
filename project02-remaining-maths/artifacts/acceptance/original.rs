//! Compare the starting pair with the final public consumer, using the original research.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn run(cmd: &mut Command) -> Vec<u8> {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{cmd:?} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}
fn eq(data: &[u8], other: &Path) {
    let expected = fs::read(other).unwrap_or_else(|e| panic!("{} {e}", other.display()));
    assert!(
        data == expected,
        "{} differs: {} vs {} bytes",
        other.display(),
        data.len(),
        expected.len()
    );
}
fn main() {
    let [d, m, p, folder, after]: [PathBuf; 5] = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    fs::create_dir(&folder).unwrap();
    let root = folder.canonicalize().unwrap();
    let dm = root.join("dm");
    let mt = root.join("mt");
    for (repo, rev, dest) in [
        (&d, "2f32bf25ec4bca03190626ffd6351d9b56ad703f", &dm),
        (&m, "e0481968d9b093d381e169a0305c89e002a05259", &mt),
    ] {
        fs::create_dir(dest).unwrap();
        let tar = dest.with_extension("tar");
        run(Command::new("git")
            .current_dir(repo)
            .args(["archive", rev, "-o"])
            .arg(&tar));
        run(Command::new("tar").arg("-xf").arg(tar).arg("-C").arg(dest));
    }
    let home = root.join("home");
    fs::create_dir_all(home.join("registry")).unwrap();
    let reg = after.join("home/registry");
    run(Command::new("cp")
        .arg("-R")
        .arg(reg.join("index"))
        .arg(reg.join("cache"))
        .arg(home.join("registry")));
    fs::write(
        home.join("config.toml"),
        format!("[patch.crates-io]\nmusic-comp-discrete-maths = {{ path = {dm:?} }}\n"),
    )
    .unwrap();
    let target = root.join("target");
    let cargo = |dir: &Path, args: &[&str]| {
        run(Command::new("cargo")
            .current_dir(dir)
            .env("CARGO_HOME", &home)
            .env("CARGO_TARGET_DIR", &target)
            .env("CARGO_NET_OFFLINE", "true")
            .env("CARGO_INCREMENTAL", "0")
            .args(args))
    };
    cargo(&mt, &["build", "--locked", "--release", "--workspace"]);
    let mut all = Vec::new();
    for line in [
        "oth identify G C B E",
        "oth identify C G D A",
        "oth identify --dyads C G D A",
        "oth identify --dyads E B C G",
        "scale C Ionian",
        "chord C# Dominant_Eleventh",
    ] {
        all.extend(run(Command::new(target.join("release/mt"))
            .current_dir(&root)
            .args(line.split_whitespace().map(|a| a.replace('_', " ")))));
    }
    eq(&all, &after.join("cli.out"));
    println!("Six CLI results match ({} bytes).", all.len());
    let client = root.join("client");
    let bins = client.join("src/bin");
    fs::create_dir_all(&bins).unwrap();
    fs::write(client.join("Cargo.toml"),format!("[package]\nname='original'\nversion='0.0.0'\nedition='2021'\n[dependencies]\nmusic-comp-discrete-maths={{path={dm:?}}}\nmusic-comp-mt={{path={:?}}}\n",mt.join("crates/mt"))).unwrap();
    let original = |file: &str| {
        run(Command::new("git").current_dir(&p).arg("show").arg(format!(
            "cb67fe8fc57803264ae0d397b6a5ede022ad9792:project02-remaining-maths/artifacts/{file}"
        )))
    };
    let probes = [
        ("dyad-graph", "expected", "dyad_graph"),
        ("fixed-dyad", "fixed-dyad", "fixed_dyad"),
        ("reading-frames", "reading-frames", "frames"),
    ];
    for (src, _, name) in probes {
        let src = format!("{src}.rs");
        let text = original(&src);
        eq(&text, &after.join(format!("client/src/bin/{name}.rs")));
        fs::write(bins.join(format!("{name}.rs")), text).unwrap();
    }
    cargo(&client, &["generate-lockfile"]);
    cargo(&client, &["build", "--release", "--locked", "--bins"]);
    for (_, fixture, name) in probes {
        let transcript =
            run(Command::new(target.join(format!("release/{name}"))).current_dir(&root));
        assert!(transcript == original(&format!("{fixture}.txt")));
        eq(&transcript, &after.join(format!("{name}.out")));
        println!(
            "{name} matches the original fixture and final release ({} bytes).",
            transcript.len()
        );
    }
}
