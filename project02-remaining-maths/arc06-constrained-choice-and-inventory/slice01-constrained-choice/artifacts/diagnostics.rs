//! Inspect the instrumented executables from one isolated cargo-llvm-cov run.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
fn members(path: &Path) -> Vec<PathBuf> {
    let mut v = fs::read_dir(path)
        .unwrap()
        .map(|x| x.unwrap().path())
        .collect::<Vec<_>>();
    v.sort();
    v
}
fn main() {
    let root = env::args().nth(1).unwrap();
    let dir = Path::new(&root).join("llvm-cov-target");
    let sys = Command::new("rustc")
        .args(["--print", "target-libdir"])
        .output()
        .unwrap();
    let llvm = Path::new(std::str::from_utf8(&sys.stdout).unwrap().trim())
        .parent()
        .unwrap()
        .join("bin/llvm-cov");
    let profiles: Vec<_> = members(&dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "profdata"))
        .collect();
    assert_eq!(profiles.len(), 1);
    let mut command = Command::new(llvm);
    command
        .arg("export")
        .arg(format!("-instr-profile={}", profiles[0].display()))
        .args(["--dump", "--num-threads=1"]);
    let mut n = 0;
    for p in members(&dir.join("debug/deps")) {
        if p.extension().is_none() && p.is_file() {
            command.arg("-object").arg(p);
            n += 1;
        }
    }
    assert!(n > 0);
    let o = command.stdout(Stdio::null()).output().unwrap();
    let log = String::from_utf8(o.stderr).unwrap();
    println!("{n} executables\n{log}");
    assert!(o.status.success());
    for l in log.lines().filter(|l| l.contains("hash-mismatch")) {
        assert!(
            ["hashbrown", "petgraph", "memchr", "foldhash"]
                .iter()
                .any(|name| l.contains(name)),
            "Review unknown diagnostic {l}"
        );
    }
}
