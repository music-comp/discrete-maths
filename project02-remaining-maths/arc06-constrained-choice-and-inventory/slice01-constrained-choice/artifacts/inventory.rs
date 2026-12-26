//! Compare named Git trees to the inherited file register, with no working-tree discovery.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
    process::Command,
};
type Tree = BTreeMap<String, String>;
fn tree(repo: &str, rev: &str) -> Tree {
    let o = Command::new("git")
        .args(["-C", repo, "ls-tree", "-r", "-z", rev])
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{rev} {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout)
        .unwrap()
        .split_terminator('\0')
        .map(|r| {
            let (meta, name) = r.split_once('\t').unwrap();
            (
                name.to_owned(),
                meta.split_whitespace().nth(2).unwrap().to_owned(),
            )
        })
        .collect()
}
fn paths(t: &Tree) -> BTreeSet<String> {
    t.keys().filter(|p| p.ends_with(".rs")).cloned().collect()
}
fn disposition(p: &str) -> &'static str {
    if p.contains("tests/") || p.ends_with("_tests.rs") {
        return "Independent regression or fixture";
    }
    if p.starts_with("src/") {
        return "Provider operations and exports";
    }
    if p.starts_with("crates/mt-cli/") {
        return "CLI parsing and rendering";
    }
    if p.starts_with("crates/mt/examples/") {
        return "Examples and active MIDI";
    }
    let name = p
        .strip_prefix("crates/mt/src/")
        .unwrap_or_else(|| panic!("{p}"));
    match name.split('/').next().unwrap() {
        "analysis" | "harmony" | "scale" | "chord" | "neo_riemannian" => {
            "Harmonic relations and actions"
        }
        "note" | "interval" | "counterpoint" | "figured_bass" => "Written notes and interval rules",
        "set_class" => "Finite sets and catalogues",
        "oth" => "Dyads, time and spelling",
        "quintal" | "quartal" => "Graph, stacks and geometry",
        "harmonize" | "voice_leading" => "Candidate choice and movement",
        "lib.rs" => "Exports and library docs",
        _ => panic!("unmapped {name}"),
    }
}
fn listed(section: &str) -> BTreeMap<String, String> {
    let mut map = Tree::new();
    for line in section
        .lines()
        .filter(|l| l.starts_with("| `") || l.starts_with("| +`"))
    {
        let path = line.split('`').nth(1).unwrap();
        if path.ends_with(".rs") {
            assert!(
                map.insert(
                    path.to_string(),
                    line.split_once(" | ")
                        .unwrap()
                        .1
                        .trim_end_matches(" |")
                        .to_string()
                )
                .is_none(),
                "{path}"
            );
        }
    }
    map
}
fn main() {
    let [d, dr, m, mr, q]: [String; 5] =
        env::args().skip(1).collect::<Vec<_>>().try_into().unwrap();
    let prior=fs::read_to_string(Path::new(&q).join("project08-discrete-maths-migration/arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/artifacts/files.md")).unwrap();
    let (old, rows) = prior.split_once("## Active files").unwrap();
    let old = listed(old);
    let rows = listed(rows);
    let revs = [
        "20c9f2ad846eb3126106c44b4f8b80bb6873fed3",
        "f56c915b2afe715f7f21c0fb4fca24e4669d2d60",
        "2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef",
        "201904aa3839ca167e4ec9439985611cf7d9b29a",
        "e0481968d9b093d381e169a0305c89e002a05259",
        "885b0715ac20e323bef38575f7308e9ab3d0d433",
        "a14d71d15e627f5c074773c4616fb349b5ec3640",
        "821d5e854f67ec9f2289cd4169c21d19714fa469",
        "d8fb58e4e5c3e5a9a00e00102bd29ae1107118a4",
        "20208ff39f0d3c8e5981d9ac38ea552891f9ca47",
        "3f873eb2b849ec1ae3678ae3febfdf7c19613aef",
        &mr,
    ];
    let dm = [
        "2f32bf25ec4bca03190626ffd6351d9b56ad703f",
        "a46a747a0a2c6034a7114f6289bcb81bff37591f",
        "d289b5e39af572d84fdafc9ba6f81d337f7ff028",
        "29e18aec828837c27ad007393bc532d0f360384b",
        "5be77b7b7c152044044c8aa820a12455f922ac6e",
        "1bfa7ed4e06366917add1433532d7e6c285614d9",
        "0220731d96ba984ae447615925bac105fd734880",
        &dr,
    ];
    let mt: Vec<Tree> = revs.iter().map(|rev| tree(&m, rev)).collect();
    let original = paths(&mt[0]);
    assert_eq!(original.len(), 65);
    assert_eq!(original, old.keys().cloned().collect());
    assert_eq!(paths(&mt[3]), rows.keys().cloned().collect());
    let introduced = paths(&mt[3])
        .difference(&paths(&mt[1]))
        .cloned()
        .collect::<BTreeSet<_>>();
    let marked: BTreeSet<_> = prior
        .lines()
        .filter(|l| l.starts_with("| +`"))
        .map(|l| l.split('`').nth(1).unwrap().to_owned())
        .collect();
    assert_eq!(introduced, marked);
    println!("# Source population and provenance\n\n[Operation map](operations.md) · [Replay](README.md)\n");
    println!("## Inherited witness\n\nAll {} Rust files in {} agree with the Project08 Arc06 file register. Successors and retirement notes below retain its original references. The previous register's 161 current rows and its additions relative to the 153-file reference also match Git.\n",original.len(),revs[0]);
    println!("| Original | Recorded successor | Recorded disposition |\n|---|---|---|");
    for (name, note) in old {
        println!("| `{name}` | {note} |");
    }
    for (name, revisions, repo) in [
        ("discrete-maths", dm.as_slice(), &d),
        ("mt-rs", &revs[1..], &m),
    ] {
        println!("\n## {name}\n\nIn chronological order, compare tracked populations and every Rust blob across all six arcs, including the separate Arc03 compiler fix and new pin. A dot denotes the same blob as the preceding column. A dash denotes absence. Abbreviated blob IDs identify additions and replacements.\n");
        let range = format!(
            "{}..{}",
            revisions[revisions.len() - 8],
            revisions.last().unwrap()
        );
        let all = Command::new("git")
            .args(["-C", repo, "rev-list", "--reverse", &range])
            .output()
            .unwrap();
        assert!(all.status.success());
        assert_eq!(
            String::from_utf8(all.stdout)
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            &revisions[revisions.len() - 7..]
        );
        let trees: Vec<_> = revisions.iter().map(|rev| tree(repo, rev)).collect();
        let mut union = BTreeSet::new();
        let mut prior = None;
        for (i, (rev, t)) in revisions.iter().zip(&trees).enumerate() {
            let s = paths(t);
            let delta = prior
                .map(|t0: &Tree| {
                    let s0 = paths(t0);
                    let changed = s.intersection(&s0).filter(|k| t[*k] != t0[*k]).count();
                    format!(
                        ", {} added, {} removed, {changed} changed",
                        s.difference(&s0).count(),
                        s0.difference(&s).count()
                    )
                })
                .unwrap_or_default();
            println!(
                "* {} · `{rev}` · {} tracked paths, {} Rust{delta}",
                i + 1,
                t.len(),
                s.len()
            );
            prior = Some(t);
            union.extend(s);
        }
        let final_tree = trees.last().unwrap();
        for filename in ["crates/mt/Cargo.toml", "crates/mt-cli/Cargo.toml"] {
            assert_eq!(
                trees[trees.len() - 2].get(filename),
                final_tree.get(filename)
            );
        }
        for f in ["Cargo.toml", "Cargo.lock", "LICENSE"] {
            assert_eq!(trees[trees.len() - 2][f], final_tree[f]);
        }
        assert!(final_tree.contains_key("AGENTS.md"));
        for k in final_tree.keys() {
            assert!(
                ![".py", ".sh", ".js", ".ts", ".rb", ".pl"]
                    .iter()
                    .any(|ext| k.ends_with(ext)),
                "{k}"
            );
        }
        println!(
            "\n| Path | {} | Review area |",
            (1..=trees.len())
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(" | ")
        );
        println!("|{}", "---|".repeat(trees.len() + 2));
        for file in union {
            print!("| `{file}` |");
            let mut previous = None;
            for t in &trees {
                let current = t.get(&file);
                let id = match current {
                    None => "-",
                    Some(_) if current == previous => ".",
                    Some(s) => &s[..10],
                };
                print!(" {id} |");
                previous = current;
            }
            assert!(final_tree.contains_key(&file), "unreviewed removal {file}");
            println!(" {} |", disposition(&file));
        }
    }
}
