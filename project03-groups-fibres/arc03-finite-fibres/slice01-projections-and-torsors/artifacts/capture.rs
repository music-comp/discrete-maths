//! Capture exact native-command output as durable independent-review evidence.
use std::{env, fs, process::{Command, ExitCode}};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().collect();
    assert!(args.len() >= 3, "capture LOG EXECUTABLE [ARGS...]");
    let output = Command::new(&args[2]).args(&args[3..]).output().unwrap();
    let mut log = format!("command: {:?}\nstatus: {}\nstdout:\n", &args[2..], output.status).into_bytes();
    log.extend_from_slice(&output.stdout);
    log.extend_from_slice(b"\nstderr:\n");
    log.extend_from_slice(&output.stderr);
    fs::write(&args[1], &log).unwrap();
    println!("{}; evidence {}", output.status, args[1].to_string_lossy());
    if !output.status.success() {
        eprintln!("{}", String::from_utf8_lossy(&log));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
