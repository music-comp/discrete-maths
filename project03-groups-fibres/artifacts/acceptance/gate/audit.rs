use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
fn scan(path: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            scan(&entry.path(), files)?;
        } else {
            files.push(entry.path());
        }
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let z = PathBuf::from("/private/tmp/dmaccept.xwJTKghW");
    let project = z.join("planning/project03-groups-fibres");
    let mut files = Vec::new();
    scan(&project, &mut files)?;
    files.sort();
    let ledgers: Vec<_> = files
        .iter()
        .filter(|p| p.file_name().is_some_and(|s| s == "ledger.md"))
        .collect();
    let mut counts = [0usize; 3];
    let mut report = String::new();
    for ledger in ledgers {
        let depth = ledger.strip_prefix(&project)?.components().count();
        let text = fs::read_to_string(ledger)?;
        let rows: Vec<_> = text
            .lines()
            .filter(|s| s.starts_with("| GF") || s.starts_with("| A") || s.starts_with("| S"))
            .collect();
        let bucket = match depth {
            1 => 0,
            2 => 1,
            3 => 2,
            _ => return Err("unexpected ledger depth".into()),
        };
        counts[bucket] += rows.len();
        if bucket > 0 {
            assert!(
                rows.iter().all(|s| s.contains("| done |")),
                "open child row: {}",
                ledger.display()
            );
        }
        report.push_str(&format!(
            "{}: {} rows\n",
            ledger.strip_prefix(&project)?.display(),
            rows.len()
        ));
    }
    assert_eq!(counts, [16, 26, 48]);
    report.push_str(&format!("COUNTS {counts:?}\n"));
    let scripts: Vec<_> = files
        .iter()
        .filter(|p| {
            p.extension()
                .is_some_and(|x| ["sh", "py", "js", "ts", "rb", "pl"].iter().any(|e| x == *e))
        })
        .collect();
    assert!(
        scripts.is_empty(),
        "unexpected non-Rust helper: {scripts:?}"
    );
    report.push_str("No Project03 non-Rust script/helper extensions found; retained older helpers outside Project03 are archival and were not executed.\n");
    for (name, args) in [
        ("source-pin", vec!["rev-parse", "HEAD", "HEAD^{tree}"]),
        ("source-status", vec!["status", "--porcelain=v1"]),
        (
            "source-scope",
            vec![
                "diff",
                "--name-status",
                "1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae",
                "9c5ac78a19640b1cc5a3d558245a2349b178c81c",
            ],
        ),
        (
            "source-check",
            vec![
                "diff",
                "--check",
                "1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae",
                "9c5ac78a19640b1cc5a3d558245a2349b178c81c",
            ],
        ),
        (
            "provenance-history",
            vec![
                "log",
                "--format=%H %an %s",
                "1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae..9c5ac78a19640b1cc5a3d558245a2349b178c81c",
            ],
        ),
    ] {
        let output = Command::new("git")
            .arg("-C")
            .arg(z.join("source"))
            .args(&args)
            .output()?;
        assert!(output.status.success());
        fs::write(z.join("gate").join(format!("{name}.txt")), &output.stdout)?;
        report.push_str(&format!("{name}: {}\n", output.status));
    }
    let archive = z.join("gate/stable/dist/music-comp-discrete-maths-0.1.0");
    let vcs = fs::read_to_string(archive.join(".cargo_vcs_info.json"))?;
    assert!(vcs.contains("9c5ac78a19640b1cc5a3d558245a2349b178c81c"));
    for file in ["LICENSE", "NOTICE.md", "README.md"] {
        assert_eq!(
            fs::read(archive.join(file))?,
            fs::read(z.join("source").join(file))?
        );
    }
    for (shipped, original) in [
        (
            "examples/four_returns/walk.txt",
            "planning/artifacts/four-returns/walk.txt",
        ),
        (
            "examples/four_returns/Four-returns.mid",
            "planning/artifacts/four-returns/Four-returns.mid",
        ),
    ] {
        assert_eq!(
            fs::read(archive.join(shipped))?,
            fs::read(z.join(original))?
        );
    }
    report.push_str("Archive VCS pin exact; notices, licence, README match source; transcript and MIDI match original planning score bytes.\n");
    let study_client = z.join("gate/archive-stable");
    fs::copy(
        project.join("artifacts/acceptance/confluence.rs"),
        study_client.join("src/bin/confluence.rs"),
    )?;
    let output = Command::new("cargo")
        .current_dir(&study_client)
        .args(["run", "--locked", "--offline", "--bin", "confluence", "--"])
        .arg(archive.join("examples/four_returns"))
        .output()?;
    let study_log = format!(
        "STATUS {}\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    fs::write(z.join("gate/confluence.log"), &study_log)?;
    assert!(output.status.success(), "{study_log}");
    assert_eq!(
        fs::read(study_client.join("confluence.mid"))?,
        fs::read(project.join("artifacts/acceptance/confluence.mid"))?
    );
    report
        .push_str("Supplementary Confluence independently replayed; preserved MIDI bytes match.\n");
    println!("{report}{study_log}");
    fs::write(z.join("gate/audit-results.txt"), report)?;
    Ok(())
}
