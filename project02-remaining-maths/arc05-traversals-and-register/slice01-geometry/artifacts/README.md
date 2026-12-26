# Reproduce the traversal and register checks

Use the two release repositories and their planning worktrees. Each source repository must contain the two commits named in [results](results.md). Use installed Rust toolchains with rustfmt and Clippy, the workspace's Make and Python prerequisites and cargo-llvm-cov with llvm-tools-preview for coverage. A complete local registry cache is optional. With one, set REPLAY_CACHE to that Cargo home.

```bash
b="$HOME/lab/music-comp"
d="$b/discrete-maths/.worktrees"
m="$b/mt-rs/.worktrees"
a="$d/planning/project02-remaining-maths/arc05-traversals-and-register/slice01-geometry/artifacts"
args=("$d/release-0.1.x" "$m/release-0.8.x" "$d/planning" "$m/planning")
RUSTUP_TOOLCHAIN=1.91.0 bash "$a/replay.sh" "${args[@]}"
COVERAGE=yes RUSTUP_TOOLCHAIN=1.95.0 bash "$a/replay.sh" "${args[@]}"
RUSTUP_TOOLCHAIN=1.101.0 bash "$a/current.sh" "${args[@]}"
```

Each script creates new temporary directories and builds immutable Git exports. The former [Arc04 checks](../../../arc04-finite-actions/slice01-transformations/artifacts/README.md) supply the previous feature and consumer fixtures. [replay.sh](replay.sh) uses the older Cargo layout expected by the historical harnesses. [current.sh](current.sh) resolves dependency paths from Cargo's build output on Rust 1.101. The unpatched registry probe stays separate.

* [geometry.rs](geometry.rs) uses both libraries in a public client. [returns.py](returns.py) compares its opening and four phrase endings against the [preserved walk](../../../../artifacts/four-returns/walk.txt). Rebuild the [original MIDI](../../../../artifacts/four-returns/Four-returns.mid) and verify its notes and timing with the original Rust check.
* [oracle.rs](oracle.rs) enumerates directed graphs and tests against independent orderings and widened arithmetic. The separate [baseline probe](compare.rs) compares ordered answers and failures across the migration. [anchors.py](anchors.py) compares guide links with the declarations they actually named in the baseline.
* The adopter's earlier Project08 stack-check.rs, voices.rs and all-voices.rs exercise both families, ranked placements, duplicate classes, finite MIDI failures and the exact four-state stopping rule. The physical scan covers every strictly ascending MIDI quartet. The test does not assume that every such quartet is a legal OTH stack.

## Supplemental diagnostic check

Run this after either replay.sh run with the same toolchain. Set `record` to the directory printed after “Evidence under”. This check adds a standalone client to the temporary package test directory. It exercises all error messages and follows the nested Rust error sources. The large step count verifies early termination when the fourth destination fails.

```bash
stage=$(sed -n 's/^Stage evidence: //p' "$record/package.log")
cp "$a/errors.rs" "$stage/client/src/bin/errors.rs"
CARGO_HOME="$stage/cargo-home" CARGO_TARGET_DIR="$stage/client-target" CARGO_NET_OFFLINE=true \
    cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin errors
```
