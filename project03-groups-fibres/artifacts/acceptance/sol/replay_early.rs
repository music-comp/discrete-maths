//! Sol's final-candidate replay of preserved public Arc01--06 oracles.
use std::{env, fs, path::Path, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 {
        return Err("usage: replay_early Z SOL_MATRIX_OUTPUT".into());
    }
    let z = Path::new(&args[1]);
    let out = Path::new(&args[2]);
    let client = out.join("client");
    fs::create_dir_all(client.join("src/bin"))?;
    fs::create_dir_all(client.join("tests"))?;
    let inputs = [
        (
            "arc01-finite-groups/slice01-actions/artifacts/catalogue.rs",
            "src/bin/arc01_catalogue.rs",
            false,
        ),
        (
            "arc01-finite-groups/slice01-actions/artifacts/independent.rs",
            "tests/arc01_independent.rs",
            true,
        ),
        (
            "arc02-generalised-transposition/slice01-aligned-scales/artifacts/catalogue.rs",
            "src/bin/arc02_catalogue.rs",
            false,
        ),
        (
            "arc02-generalised-transposition/slice01-aligned-scales/artifacts/independent.rs",
            "src/bin/arc02_independent.rs",
            false,
        ),
        (
            "arc03-finite-fibres/slice01-projections-and-torsors/artifacts/catalogue.rs",
            "src/bin/arc03_catalogue.rs",
            false,
        ),
        (
            "arc03-finite-fibres/slice01-projections-and-torsors/artifacts/independent.rs",
            "src/bin/arc03_independent.rs",
            false,
        ),
        (
            "arc04-edge-transport/slice01-checked-connections/artifacts/independent.rs",
            "src/bin/arc04_independent.rs",
            false,
        ),
        (
            "arc05-cycles-and-holonomy/slice01-cycle-basis/artifacts/catalogue1.rs",
            "src/bin/arc05_cycles_catalogue.rs",
            false,
        ),
        (
            "arc05-cycles-and-holonomy/slice01-cycle-basis/artifacts/independent.rs",
            "src/bin/arc05_cycles_independent.rs",
            false,
        ),
        (
            "arc05-cycles-and-holonomy/slice02-holonomy-and-frames/artifacts/independent.rs",
            "src/bin/arc05_holonomy_independent.rs",
            false,
        ),
        (
            "arc06-lifted-search/slice01-lifted-search/artifacts/independent.rs",
            "src/bin/arc06_search_independent.rs",
            false,
        ),
    ];
    let mut summary = String::new();
    for (input, destination, is_test) in inputs {
        let source = z.join("planning/project03-groups-fibres").join(input);
        let target = client.join(destination);
        fs::copy(&source, &target)?;
        assert_eq!(fs::read(&source)?, fs::read(&target)?);
        fs::copy(z.join("fixtures/walk.txt"), client.join("src/bin/walk.txt"))?;
        let name = target.file_stem().ok_or("missing file stem")?;
        let mut cmd = Command::new("cargo");
        cmd.current_dir(&client);
        if is_test {
            cmd.args(["test", "--test"]);
        } else {
            cmd.args(["run", "--bin"]);
        }
        cmd.arg(name).args(["--locked", "--offline"]);
        let output = cmd.output()?;
        let mut log = format!(
            "SOURCE {source:?}\nCOMMAND {cmd:?}\nSTATUS {}\n",
            output.status
        );
        log.push_str(&String::from_utf8_lossy(&output.stdout));
        log.push_str(&String::from_utf8_lossy(&output.stderr));
        fs::write(out.join(format!("{}.log", name.to_string_lossy())), log)?;
        if !output.status.success() {
            return Err(format!("failed {name:?}; see saved log").into());
        }
        summary.push_str(&format!(
            "PASS {name:?}\n{}",
            String::from_utf8_lossy(&output.stdout)
        ));
    }
    fs::write(out.join("early-summary.txt"), &summary)?;
    print!("{summary}");
    Ok(())
}
