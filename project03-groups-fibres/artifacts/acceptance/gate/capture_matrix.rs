use std::{
    fs::File,
    path::PathBuf,
    process::{Command, Stdio},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let z = PathBuf::from("/private/tmp/dmaccept.xwJTKghW");
    let log = File::create(z.join("gate/msrv-matrix.log"))?;
    let status = Command::new(z.join("matrix"))
        .arg(z.join("source"))
        .arg(z.join("gate/msrv"))
        .arg(z.join("mt"))
        .arg(z.join("fixtures/search.rs"))
        .stdout(Stdio::from(log.try_clone()?))
        .stderr(Stdio::from(log))
        .status()?;
    println!("Independent 1.91.0 matrix: {status}; gate/msrv-matrix.log");
    if !status.success() {
        return Err("minimum-compiler matrix failed".into());
    }
    Ok(())
}
