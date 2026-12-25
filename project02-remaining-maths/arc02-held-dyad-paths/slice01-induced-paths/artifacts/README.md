# Replay the held-dyad checks

The two release object databases supply the immutable source revisions. Use the paired planning worktrees at the commits containing this increment. No source checkout changes during replay. Bash, Git, make, tar, Python 3 with tomllib and tarfile.data_filter, shasum, stable Rust and 1.91.0 with Clippy and rustfmt are required. Stable coverage also needs cargo-llvm-cov and llvm-tools.

From this directory, with the two repositories side by side, run

~~~bash
set -e
dm="$HOME/lab/music-comp/discrete-maths"
mt="$HOME/lab/music-comp/mt-rs"
for tool in 1.91.0 stable; do
    export RUSTUP_TOOLCHAIN="$tool" COVERAGE=no
    if [[ "$tool" == stable ]]; then export COVERAGE=yes; fi
    bash replay.sh "$dm" "$mt" "$dm/.worktrees/planning" "$mt/.worktrees/planning"
done
~~~

For an offline run, first export REPLAY_CACHE="$HOME/.cargo" with a complete registry index and cache. Provide an appropriate RUSTUP_HOME if the MSRV components are installed separately. Each run prints a private evidence directory containing baseline.log, provider.log, adopter.log and package.log. Staging writes its own path in package.log. Source exports and compiled targets are temporary. Never patch a normal Cargo home.

## Evidence

* [replay.sh](replay.sh) binds both source pairs. It reuses [Arc01's checks](../../../arc01-dyad-compatibility/slice01-common-neighbours/artifacts/README.md) for the fixture, CLI and lineage comparisons, native matrix, coverage diagnostics, dependency provenance and staged package paths. It adds the new optimised test target and extracts all three new Rust examples. It exits on a failing child.
* [held.rs](held.rs) runs in the extracted client with both libraries. It checks the musical example and a counterexample, and exercises the general API independently of the music.
* [oracle.rs](oracle.rs) is Sol's independent test program. It reconstructs legal sets from permutations, builds chord adjacency, and compares path order and single-vertex deletion on finite domains. Expected values come from separate calculations.
* [symmetry.rs](symmetry.rs) checks that transposing or reflecting a query carries the complete set of routes and the complete set of separators to those of the transformed query. It treats routes as ordered sequences but ignores presentation order among tied answers. Sorting the pitch classes after a transformation may change that presentation order.
* [Results](results.md) distinguish real builds from staged packaging, including the remaining registry prerequisite. See the [review](../cdc-verification.md) for the scope of independent reproduction.

* [study.py](study.py) takes the three sequences emitted by the checked client and writes the 80 bpm MIDI study in the evidence directory. [check-study.py](check-study.py) decodes it separately. The score is also in mt-rs project09-dyad-space-and-remaining-maths/arc02-held-dyad-paths/slice01-induced-paths/artifacts.
* [Client output](clients.txt) retains the independent checks. The [reviewer's original runner](sol/replay.sh), [example extractor](sol/extract-examples.py) and [output](sol/final-replay.log) record Sol's separate execution. To use that runner, copy the sol directory into a private directory with sibling dm and mt clones at the recorded commits. Copy oracle.rs into sol, seed sol/cargo-home/registry with index and cache, then run bash sol/replay.sh with the two full commit IDs. Use a fresh directory for each run. The top-level replay is the portable entry point.
