# Replaying the two packages

Use a fresh output directory for each run. The [Rust runner](replay.rs) reads clean Git worktrees at their actual HEAD, makes detached scratch clones and builds the archives there. The [manifest](Cargo.toml) and lockfile describe the verifier alone. Use absolute paths without spaces for outputs. The runner uses offline Cargo resolution. Cache the pinned dependencies and a toolchain with rustfmt and Clippy first.

From this directory, choose either supported toolchain and substitute absolute paths for the four capitalised names. Set CARGO_TARGET_DIR to a scratch location outside planning when building the verifier.

```text
cargo build --locked --offline --target-dir BUILD
BUILD/debug/replay DM_OUT provider DM_WORKTREE
BUILD/debug/replay MT_OUT consumer MT_WORKTREE DM_OUT/dist/music-comp-discrete-maths-0.1.0
```

For candidate checks append a Rust file path to either command to add an external probe. The runner uses the current compiler for all child commands. When switching compilers set RUSTUP_TOOLCHAIN explicitly, including for worktrees with their own toolchain file. The filenames here assume the existing development versions. Check them before replay on a different base.

## Evidence boundary

The provider path performs a native package build. The consumer path uses a disposable Cargo patch and lockfile. It stages both packages with `--no-verify`, checks extracted sources, builds an installed CLI using both local packages and executes the README in an external client. Inspect the resulting `source.json` and `installed.json`, trees and archive digests. No new version is available from the registry through this rehearsal.

In the first baseline trial, searching the metadata text counted the registry requirement as a second package. The runner now parses the resolved package list. In the second trial, Clippy did not receive the command-line override and refused the lockfile. A scoped config at the scratch root fixed this. The successful 0.1.0 and 0.8.0 baseline is recorded in the [arc plan](../../arc-plan.md#baseline-rehearsal). No claim about source changes follows from these baseline results.
