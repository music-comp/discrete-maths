use std::{env, fs, process::Command};
fn main() {
    let root = env::current_dir().unwrap();
    let mut fails = vec![];
    for (tag, lib, v) in [
        ("dm01", "music-comp-discrete-maths", "0.1.0"),
        ("mt08", "music-comp-mt", "0.8.0"),
        ("dm02", "music-comp-discrete-maths", "0.2.0"),
        ("mt09", "music-comp-mt", "0.9.0"),
    ] {
        let mt = tag.starts_with("mt");
        let base = root.join(tag);
        let client = root.join(format!("external-{tag}"));
        fs::create_dir_all(client.join("src")).unwrap();
        let mut pages = vec![base.join("README.md")];
        if mt {
            let mut guides: Vec<_> = fs::read_dir(base.join("docs/skills/library/guides"))
                .unwrap()
                .map(|p| p.unwrap().path())
                .filter(|p| p.extension().is_some_and(|e| e == "md"))
                .collect();
            guides.sort();
            pages.extend(guides);
        }
        for p in ["docs/getting-started.md", "docs/advanced-studies.md"] {
            if base.join(p).exists() {
                pages.push(base.join(p));
            }
        }
        let f = if mt { ",features=['midi','serde']" } else { "" };
        fs::write(client.join("Cargo.toml"),format!("[package]\nname='docs-{tag}'\nversion='0.1.0'\nedition='2021'\n[dependencies]\n{lib}={{version='={v}'{f}}}\n{}",if mt{"serde_json='1'\n"}else{""})).unwrap();
        let mut src = String::new();
        let mut n = 0;
        for (i, path) in pages.iter().enumerate() {
            let s = fs::read_to_string(path).unwrap();
            let cnt = s.matches("```rust\n").count();
            n += cnt;
            println!(
                "{tag} {} {cnt} Rust blocks",
                path.file_name().unwrap().to_string_lossy()
            );
            src.push_str(&format!(
                "#[doc=include_str!({:?})]\npub mod page{i} {{}}\n",
                path
            ));
        }
        fs::write(client.join("src/lib.rs"), src).unwrap();
        for tc in ["stable", "1.91.0"] {
            let target = root.join(format!("reader-{tc}"));
            let run = |args: &[&str]| {
                Command::new("cargo")
                    .arg(format!("+{tc}"))
                    .args(args)
                    .env("CARGO_TARGET_DIR", &target)
                    .current_dir(&client)
                    .output()
                    .unwrap()
            };
            let out = run(&["test", "--doc", "--offline", "--", "--test-threads=3"]);
            let text = String::from_utf8_lossy(&out.stdout);
            let counts: usize = text
                .lines()
                .filter(|l| l.starts_with("test result: ok."))
                .map(|l| {
                    l.split_whitespace()
                        .nth(3)
                        .unwrap()
                        .parse::<usize>()
                        .unwrap()
                })
                .sum();
            fs::write(
                client.join(format!("{tc}.log")),
                [out.stdout.as_slice(), out.stderr.as_slice()].concat(),
            )
            .unwrap();
            println!(
                "{tag} {tc}: {counts} passed / {n} explicit Rust fences, {}",
                out.status
            );
            if !out.status.success() || counts < n {
                fails.push(format!("{tag}-{tc}"))
            }
            let tree = run(&["tree", "--offline", "--locked", "--prefix", "none"]);
            assert!(tree.status.success());
            let tree = String::from_utf8(tree.stdout).unwrap();
            for dep in tree.lines().filter(|s| s.starts_with("music-comp-")) {
                assert!(!dep.contains('/'));
                println!("{dep}");
            }
            assert!(tree.contains(&format!("{lib} v{v}")));
            if mt {
                assert!(tree.contains(if tag == "mt08" {
                    "music-comp-discrete-maths v0.1.0"
                } else {
                    "music-comp-discrete-maths v0.2.0"
                }));
            }
        }
    }
    assert!(fails.is_empty(), "{fails:?}");
}
