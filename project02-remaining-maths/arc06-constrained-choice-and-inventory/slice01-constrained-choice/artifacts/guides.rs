//! Check baseline targets rather than only checking that the new links fit in the file.
use std::{collections::BTreeMap, env, fs, path::Path};
fn targets(root: &Path) -> BTreeMap<String, (usize, String)> {
    let mut references = BTreeMap::new();
    let guides = root.join("docs/skills/library/guides");
    let mut files = fs::read_dir(&guides)
        .unwrap()
        .map(|x| x.unwrap().path())
        .collect::<Vec<_>>();
    files.sort();
    for file in files {
        if file.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        for line in fs::read_to_string(&file).unwrap().lines() {
            for part in line.split("](").skip(1) {
                let url = part.split(')').next().unwrap();
                let Some((p, n)) = url.rsplit_once("#L") else {
                    continue;
                };
                let n: usize = n.parse().unwrap();
                let text = fs::read_to_string(guides.join(p)).unwrap();
                let row = text.lines().nth(n - 1).unwrap().trim().to_owned();
                let key = format!(
                    "{} {} {}",
                    file.file_name().unwrap().to_string_lossy(),
                    p,
                    references.len()
                );
                references.insert(key, (n, row));
            }
        }
    }
    references
}
fn main() {
    let [a, b]: [String; 2] = env::args().skip(1).collect::<Vec<_>>().try_into().unwrap();
    let old = targets(Path::new(&a));
    let new = targets(Path::new(&b));
    let mut failed = 0;
    for (key, (n, row)) in &old {
        let Some((target, text)) = new.get(key) else {
            eprintln!("missing {key}");
            failed += 1;
            continue;
        };
        if row != text {
            eprintln!("{key} old {n}: {row} new {target}: {text}");
            failed += 1;
        }
    }
    println!(
        "{} previous guide line links, {} current, {failed} changes of target",
        old.len(),
        new.len()
    );
    assert_eq!(failed, 0);
    assert_eq!(old.len(), 67);
    assert_eq!(new.len(), 67);
}
