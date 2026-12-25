# Reproduce the finite action checks

Use four repository paths, in this order. The two source repositories must have the recorded release commits. The two planning worktrees hold the verification programs.

```bash
b="$HOME/lab/music-comp"
d="$b/discrete-maths/.worktrees"
m="$b/mt-rs/.worktrees"
a="$d/planning/project02-remaining-maths/arc04-finite-actions/slice01-transformations/artifacts"
args=("$d/release-0.1.x" "$m/release-0.8.x" "$d/planning" "$m/planning")
RUSTUP_TOOLCHAIN=1.91.0 bash "$a/replay.sh" "${args[@]}"
COVERAGE=yes RUSTUP_TOOLCHAIN=1.95.0 bash "$a/replay.sh" "${args[@]}"
RUSTUP_TOOLCHAIN=1.101.0 bash "$a/current.sh" "${args[@]}"
```

Use installed toolchains with Clippy and rustfmt. Coverage requires cargo-llvm-cov and llvm-tools-preview. With a complete registry cache set REPLAY_CACHE to its Cargo home for offline copies. Use Bash and the repositories' Make, Rust and Python prerequisites. Scripts create fresh scratch directories and export committed trees. The normal registry check is a separate unpatched run.

* [replay.sh](replay.sh) reuses the earlier programme checks for ordered dyads, routes and [reading frames](../../../arc03-dyadic-reading-frames/slice01-ordered-evidence/artifacts/README.md). [anchors.py](anchors.py) also resolves the six affected source declarations in guides 06 and 07. The earlier harness expects a debug/deps directory. [current.sh](current.sh) follows Cargo's reported artifact paths for Rust 1.101 and independently exercises the native matrix.
* [compare.rs](compare.rs) runs unchanged on both release pairs. Compare exact ordered transcripts, including the invalid inputs. [oracle.rs](oracle.rs) supplies independent arithmetic and direct adjacency checks, so agreement with a mistaken baseline would not suffice.
* [actions.rs](actions.rs) runs on both native libraries and staged packages. [mirror.py](mirror.py) constructs a reflected eight-bar study from its output and checks the MIDI. The score and performance notes live with mt-rs Project09, arc04-finite-actions/slice01-transformations/artifacts.
* [Results](results.md) record the verified revisions and boundaries. Verification here grants no publication authority.
