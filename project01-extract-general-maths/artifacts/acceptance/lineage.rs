use std::{collections::BTreeSet as Set, env, fs, process::Command};
fn git(repo: &str, args: &[&str]) -> String {
    let o = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{:?} {}",
        args,
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}
fn tree(repo: &str, rev: &str, n: usize) -> Set<String> {
    let s: Set<_> = git(repo, &["ls-tree", "-r", "--name-only", rev])
        .lines()
        .filter(|p| p.ends_with(".rs"))
        .map(str::to_owned)
        .collect();
    assert_eq!(s.len(), n, "{rev}");
    println!(
        "{repo} {} {} Rust paths",
        git(repo, &["rev-parse", &format!("{rev}^{{commit}}")]).trim(),
        n
    );
    s
}
fn rows<'a>(text: &'a str, section: &str) -> Vec<(&'a str, &'a str)> {
    let block = text
        .split_once(section)
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    block
        .lines()
        .filter(|l| l.starts_with('|'))
        .filter_map(|l| {
            let mut row = l
                .split('|')
                .skip(1)
                .map(|c| c.trim().trim_start_matches('+').trim_matches('`'));
            let a = row.next()?;
            let b = row.next()?;
            a.ends_with(".rs").then_some((a, b))
        })
        .collect()
}
fn index(text: &str, section: &str) -> Set<String> {
    let r = rows(text, section);
    let set: Set<_> = r.iter().map(|x| x.0.to_owned()).collect();
    assert_eq!(r.len(), set.len());
    set
}
fn compare(repo: &str, a: &str, b: &str, x: &Set<String>, y: &Set<String>) {
    assert!(x.is_subset(y));
    let diff = git(repo, &["diff", "--name-only", a, b, "--", "*.rs"]);
    println!(
        "\n{a} -> {b} {} added, {} modified, no removals",
        y.len() - x.len(),
        diff.lines().count() - (y.len() - x.len())
    );
    for file in diff.lines() {
        println!("{} {file}", if x.contains(file) { "M" } else { "A" });
    }
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let files = fs::read_to_string(&args[1]).unwrap();
    let pop = fs::read_to_string(&args[2]).unwrap();
    let mt = "mt08";
    let dm = "dm02";
    let original = tree(mt, "20c9f2ad846eb3126106c44b4f8b80bb6873fed3", 65);
    let start = tree(mt, "f56c915b2afe715f7f21c0fb4fca24e4669d2d60", 153);
    let base = tree(mt, "0.7.3", 155);
    let arc = tree(mt, "201904a", 161);
    let fix = tree(mt, "e0481968", 161);
    let old = tree(mt, "0.8.0", 167);
    let new = tree(mt, "0.9.0", 195);
    let first = tree(dm, "0.1.0", 20);
    let second = tree(dm, "0.2.0", 42);
    assert_eq!(original, index(&files, "## Historical witness"));
    assert_eq!(original, index(&pop, "## Inherited witness"));
    assert_eq!(arc, index(&files, "## Active files"));
    assert_eq!(old, index(&pop, "## mt-rs"));
    assert_eq!(first, index(&pop, "## discrete-maths"));
    assert!(
        git(
            mt,
            &["diff", "--name-only", "09f777b3", "0.8.0", "--", "*.rs"]
        )
        .is_empty()
    );
    let mut counts = [0; 3];
    for (file, dest) in rows(&files, "## Historical witness") {
        if let Some(i) = ["352a2b9", "c89d49a"].iter().position(|&r| r == dest) {
            let del = git(
                mt,
                &[
                    "diff",
                    "--name-only",
                    "--diff-filter=D",
                    &format!("{dest}^"),
                    dest,
                ],
            );
            assert!(
                del.lines().any(|l| l == file),
                "{file} not removed at {dest}"
            );
            counts[i] += 1;
        } else {
            assert!(old.contains(dest) && new.contains(dest), "{file} -> {dest}");
            counts[2] += 1;
        }
    }
    assert_eq!(counts, [22, 6, 37]);
    println!(
        "Historical rows 65/65: 22 MIDI retirements, 6 WASM retirements, 37 successor records in both releases"
    );
    let lic = git(mt, &["show", "20c9f2a:LICENSE"]);
    for tag in ["0.1.0", "0.2.0"] {
        assert!(git(dm, &["show", &format!("{tag}:NOTICE.md")]).contains(lic.trim()));
    }
    for rev in [
        "4eb377a", "fbabefa", "8e35eb6", "1923fcf", "e47c778", "d906a88", "87f3d08", "7b1e8ca",
    ] {
        git(mt, &["merge-base", "--is-ancestor", rev, "0.8.0"]);
        print!("{}", git(mt, &["show", "-s", "--format=%H %an %s", rev]));
    }
    compare(mt, "f56c915", "0.7.3", &start, &base);
    compare(mt, "0.7.3", "201904a", &base, &arc);
    compare(mt, "201904a", "e0481968", &arc, &fix);
    compare(mt, "e0481968", "0.8.0", &fix, &old);
    compare(mt, "0.8.0", "0.9.0", &old, &new);
    compare(dm, "0.1.0", "0.2.0", &first, &second);
    for rev in ["0.8.0", "0.9.0"] {
        let sites = git(
            mt,
            &["grep", "-l", "music_comp_discrete_maths", rev, "--", "*.rs"],
        );
        println!(
            "\n{rev} explicit provider references in {} Rust paths\n{sites}",
            sites.lines().count()
        );
    }
}
