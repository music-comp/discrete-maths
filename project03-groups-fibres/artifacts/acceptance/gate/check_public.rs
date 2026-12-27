use std::{fs, path::PathBuf, process::Command};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let z = PathBuf::from("/private/tmp/dmaccept.xwJTKghW");
    let kind = std::env::var("GATE_KIND").unwrap_or_else(|_| "stable".into());
    let client = if kind == "stable" {
        z.join("gate/public")
    } else {
        z.join(format!("gate/public-{kind}"))
    };
    let package = z.join(format!("gate/{kind}/dist/music-comp-discrete-maths-0.1.0"));
    fs::create_dir_all(client.join("src/bin"))?;
    fs::write(
        client.join("Cargo.toml"),
        format!(
            "[package]\nname=\"independent-public-gate\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[dependencies]\nmusic-comp-discrete-maths={{path={package:?}}}\npetgraph={{version=\"=0.8.3\",default-features=false,features=[\"std\"]}}\nmidly={{version=\"=0.5.3\",default-features=false,features=[\"std\",\"strict\"]}}\n"
        ),
    )?;
    for (bin, source) in [
        ("graph-gap", z.join("gate/graph-gap.rs")),
        ("composition", z.join("cc/composition.rs")),
    ] {
        fs::copy(source, client.join("src/bin").join(format!("{bin}.rs")))?;
        let mut command = Command::new("cargo");
        command
            .current_dir(&client)
            .args(["run", "--offline", "--bin", bin]);
        if bin == "composition" {
            command.arg("--").arg(package.join("examples/four_returns"));
        }
        let output = command.output()?;
        let record = format!(
            "STATUS {}\n{}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        fs::write(client.join(format!("{bin}.log")), &record)?;
        println!("{bin}\n{record}");
        if !output.status.success() {
            return Err(format!("{bin} failed").into());
        }
    }
    Ok(())
}
