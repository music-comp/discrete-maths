use std::{fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let z = PathBuf::from("/private/tmp/dmaccept.xwJTKghW");
    let project = z.join("planning/project03-groups-fibres");
    let package = z.join("gate/stable/dist/music-comp-discrete-maths-0.1.0");
    let probes = [
        (
            "gf01-02",
            "arc01-finite-groups/slice01-actions/artifacts/arc-probe.rs",
        ),
        (
            "gf03",
            "arc02-generalised-transposition/slice01-aligned-scales/artifacts/catalogue.rs",
        ),
        (
            "gf04",
            "arc03-finite-fibres/slice01-projections-and-torsors/artifacts/catalogue.rs",
        ),
        (
            "gf07",
            "arc05-cycles-and-holonomy/slice01-cycle-basis/artifacts/independent.rs",
        ),
        (
            "gf09",
            "arc05-cycles-and-holonomy/slice02-holonomy-and-frames/artifacts/arc-probe.rs",
        ),
    ];
    let mut combined = String::new();
    for (name, source) in probes {
        let client = z.join("gate/probes").join(name);
        fs::create_dir_all(client.join("src"))?;
        fs::write(
            client.join("Cargo.toml"),
            format!(
                "[package]\nname = \"gate-{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nmusic-comp-discrete-maths = {{ path = {package:?} }}\nmusic-comp-mt = {{ path = \"/private/tmp/dmaccept.xwJTKghW/mt/crates/mt\" }}\n[patch.crates-io]\nmusic-comp-discrete-maths = {{ path = {package:?} }}\n"
            ),
        )?;
        fs::copy(project.join(source), client.join("src/main.rs"))?;
        let fixture_dir = project
            .join(source)
            .parent()
            .ok_or("source parent missing")?
            .to_path_buf();
        for fixture in ["walk.txt", "catalogue.txt"] {
            let candidate = fixture_dir.join(fixture);
            if candidate.exists() {
                fs::copy(candidate, client.join("src").join(fixture))?;
            }
        }
        let output = Command::new("cargo")
            .current_dir(&client)
            .env("CARGO_TARGET_DIR", z.join("gate/probes-target"))
            .args(["run", "--offline"])
            .output()?;
        let record = format!(
            "PROBE {name}\nSOURCE {}\nSTATUS {}\n{}{}\n",
            project.join(source).display(),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        fs::write(client.join("output.txt"), &record)?;
        println!("{record}");
        combined.push_str(&record);
        if !output.status.success() {
            return Err(format!("probe {name} failed").into());
        }
    }
    fs::write(z.join("gate/probe-results.txt"), combined)?;
    Ok(())
}
