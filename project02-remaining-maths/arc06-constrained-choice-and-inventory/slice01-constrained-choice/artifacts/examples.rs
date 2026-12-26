//! Build public examples from immutable source archives in the temporary external consumer.
use std::{env, fs, path::Path, process::Command};
fn main() {
    let folder = env::args().nth(1).unwrap();
    let work = Path::new(&folder).canonicalize().unwrap();
    let client = work.join("client");
    assert!(client.join("Cargo.lock").is_file());
    let mut count = 0;
    for (source, markers) in [
        (
            "dm/README.md",
            &[
                "choice-incidence-example",
                "DirectedPaths::<3>",
                "lift_steps(12",
                "centred_distance",
                "finite_groups",
                "induced_subgraph",
                "routes.common_neighbors",
            ][..],
        ),
        (
            "mt/README.md",
            &[
                "indexed-harmonization-example",
                "ordered_successors",
                "classify_all",
                "DyadSequence",
                ".holding(",
                "DyadSpace::new",
            ][..],
        ),
        (
            "mt/docs/skills/library/guides/05-oth-sets-and-stacks.md",
            &["DyadSequence", ".holding(", "DyadSpace::new"][..],
        ),
    ] {
        let page = fs::read_to_string(work.join(source)).unwrap();
        let blocks: Vec<_> = page
            .split("```rust\n")
            .skip(1)
            .map(|s| s.split_once("\n```").unwrap().0)
            .collect();
        for mark in markers {
            let selected: Vec<_> = blocks
                .iter()
                .copied()
                .filter(|b| b.contains(mark))
                .collect();
            assert_eq!(selected.len(), 1, "{source} {mark}");
            let body = selected[0];
            let rust = if body.contains("fn main(") {
                body.to_owned()
            } else {
                format!("fn main(){{\n{body}\n}}\n")
            };
            let bin = format!("example{count}");
            fs::write(client.join(format!("src/bin/{bin}.rs")), rust).unwrap();
            let result = Command::new("cargo")
                .current_dir(&client)
                .env("CARGO_HOME", work.join("home"))
                .env("CARGO_TARGET_DIR", work.join("target"))
                .env("CARGO_NET_OFFLINE", "true")
                .env("CARGO_INCREMENTAL", "0")
                .args(["run", "--release", "--locked", "--quiet", "--bin", &bin])
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{mark} {}",
                String::from_utf8_lossy(&result.stderr)
            );
            count += 1;
        }
    }
    println!("{count} README and guide examples passed");
}
