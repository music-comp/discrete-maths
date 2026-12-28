//! Reconcile preserved D1/M1 and D2/M2 artifacts with both paired close records.
//! This reads prior artifacts; it does not claim to rerun old suites.
//! Usage: historical ARC01_GATE_ROOT ARC02_REPLAY_ROOT ARC01_STABLE_ARCHIVE_DIR
use serde_json::Value;
use std::{env, fs, path::Path, process::Command};
fn json(p: &Path) -> Value {
    serde_json::from_slice(&fs::read(p).unwrap()).unwrap()
}
fn hash(root: &Path, name: &str, expected: &str) {
    let archive = root.join(format!("{name}.crate"));
    let out = Command::new("shasum")
        .args(["-a", "256"])
        .arg(&archive)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{archive:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let actual = String::from_utf8(out.stdout).unwrap();
    assert_eq!(actual.split_whitespace().next(), Some(expected));
    print!("{actual}");
}
fn selected(meta: &Value, name: &str, path: &Path) {
    let choices: Vec<_> = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["name"] == name)
        .collect();
    assert_eq!(choices.len(), 1);
    assert!(choices[0]["source"].is_null());
    assert_eq!(
        choices[0]["manifest_path"],
        path.join("Cargo.toml").to_str().unwrap()
    );
}
fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(
        args.len(),
        4,
        "historical ARC01_GATE_ROOT ARC02_REPLAY_ROOT ARC01_STABLE_ARCHIVE_DIR"
    );
    for (pair, base, consumer, d_pin, m_pin, d_hash, m_hash, c_hash) in [
        (
            "D1/M1",
            args[1].as_str(),
            "m-stable",
            "a5914c38efcb53fa9af9e041984ba71f25ebdd3f",
            "e4bae9d9682772cbe9a1b92d96c12d298082ca54",
            "36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea",
            "3f8ce2c153f534d1f2121ebf87d093917103bae70f45f2421868f25c316f0975",
            "8d63393248e35bc6dcf1ac388ca30fc01cdd2bf6981791e7c2bc81426cad1cfd",
        ),
        (
            "D2/M2",
            args[2].as_str(),
            "c-stable",
            "a9aa43126ba695fe7c2289e331c64f2a5840ec24",
            "04e9fb758e9647a7d16e7024752ee60ddb503359",
            "0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408",
            "3be6d089274089c4322f7f7f7659fc26af4b431fd3973c2b0d3859c94f6421ba",
            "8d8e07feb244cf4eead2cc6fecbcc70bdf6f8e4d81d0b604e6ed377284bd7238",
        ),
    ] {
        let base = Path::new(base);
        let droot = base.join("d-stable");
        let mroot = base.join(consumer);
        let d = droot.join("dist/music-comp-discrete-maths-0.1.0");
        let m = mroot.join("dist/music-comp-mt-0.8.0");
        let c = mroot.join("dist/music-comp-mt-cli-0.8.0");
        assert_eq!(json(&d.join(".cargo_vcs_info.json"))["git"]["sha1"], d_pin);
        for p in [&m, &c] {
            assert_eq!(json(&p.join(".cargo_vcs_info.json"))["git"]["sha1"], m_pin);
        }
        for name in [
            consumer,
            if consumer == "m-stable" {
                "m-msrv"
            } else {
                "c-msrv"
            },
        ] {
            let root = base.join(name);
            for file in ["source.json", "installed.json"] {
                let meta = json(&root.join(file));
                selected(&meta, "music-comp-discrete-maths", &d);
                if file == "installed.json" {
                    selected(
                        &meta,
                        "music-comp-mt",
                        &root.join("dist/music-comp-mt-0.8.0"),
                    );
                }
            }
        }
        let (d_archives, m_archives) = if pair == "D1/M1" {
            (
                Path::new(&args[3]).to_path_buf(),
                Path::new(&args[3]).to_path_buf(),
            )
        } else {
            (droot.join("target/package"), mroot.join("target/package"))
        };
        hash(&d_archives, "music-comp-discrete-maths-0.1.0", d_hash);
        hash(&m_archives, "music-comp-mt-0.8.0", m_hash);
        hash(&m_archives, "music-comp-mt-cli-0.8.0", c_hash);
        println!(
            "{pair}: retained actual VCS/archive identities and both toolchains' selected stable provider path match the paired closing records"
        );
    }
}
