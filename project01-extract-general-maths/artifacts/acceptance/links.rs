use std::{fs, path::Path};
fn main() {
    let mut bad = 0;
    for name in ["dm01", "mt08", "dm02", "mt09"] {
        let dir = Path::new(name);
        let mut pages = vec![dir.join("README.md")];
        for item in [
            "docs/getting-started.md",
            "docs/advanced-studies.md",
            "docs/examples.md",
            "docs/skills/library/SKILL.md",
        ] {
            if dir.join(item).is_file() {
                pages.push(dir.join(item));
            }
        }
        if name.starts_with("mt") {
            pages.extend(
                fs::read_dir(dir.join("docs/skills/library/guides"))
                    .unwrap()
                    .map(|e| e.unwrap().path())
                    .filter(|p| p.extension().is_some_and(|e| e == "md")),
            );
        }
        let mut count = 0;
        let mut lines = 0;
        let mut external = 0;
        for page in pages {
            let mut fenced = false;
            for row in fs::read_to_string(&page).unwrap().lines() {
                if row.trim_start().starts_with("```") {
                    fenced = !fenced;
                    continue;
                }
                if fenced {
                    continue;
                }
                for link in row
                    .split("](")
                    .skip(1)
                    .filter_map(|l| l.split_once(')').map(|s| s.0))
                {
                    let (file, anchor) = link.split_once('#').unwrap_or((link, ""));
                    if file.contains("://") {
                        external += 1;
                        continue;
                    }
                    let target = if file.is_empty() {
                        page.clone()
                    } else {
                        page.parent().unwrap().join(file)
                    };
                    if !target.exists() {
                        println!("missing {page:?} {link}");
                        bad += 1;
                        continue;
                    }
                    count += 1;
                    if let Some(number) = anchor
                        .strip_prefix('L')
                        .and_then(|n| n.split('-').next())
                        .and_then(|n| n.parse::<usize>().ok())
                    {
                        let s = fs::read_to_string(&target).unwrap();
                        if number == 0 || s.lines().nth(number - 1).is_none() {
                            println!("past end {page:?} {link}");
                            bad += 1;
                        }
                        lines += 1;
                    }
                }
            }
        }
        println!(
            "{name}: {count} local inline link paths including {lines} line references, {external} external references excluded"
        );
    }
    assert_eq!(bad, 0);
}
