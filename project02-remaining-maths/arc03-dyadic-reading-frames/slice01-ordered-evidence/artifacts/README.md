# Replay the reading-frame evidence

The provider and adopter releases can be checked out anywhere. The two planning worktrees supply the studies and earlier checks. Use the release object databases containing the exact commits in [results](results.md).

From this folder, with Bash, Git, make, tar, shasum, Python 3 with tomllib and tarfile.data_filter, and Rust stable and 1.91.0 including rustfmt and Clippy, run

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

For offline mode also export REPLAY_CACHE="$HOME/.cargo" with a complete index and cache. If the MSRV components use an isolated RUSTUP_HOME, select it for that run only. Stable coverage uses cargo-llvm-cov and llvm-tools.

[replay.sh](replay.sh) reads exact Git archives and prints a private evidence directory. There, baseline.log and adopter.log track the before and after workspaces. provider.log, package.log and clients.log record the general library, staged packages and separate development build. Activity is isolated from the actual source worktrees and normal Cargo configuration. Disk use includes multiple builds and the copied cache.

* The [Arc01 checks](../../../arc01-dyad-compatibility/slice01-common-neighbours/artifacts/README.md) test the pin, metadata, transcripts, CLI, feature matrix, old public API, lint and docs. The [Arc02 programs](../../../arc02-held-dyad-paths/slice01-induced-paths/artifacts/README.md) cover all held views, the two endpoint questions, symmetry and the earlier score. Separate targets isolate clients from artefacts built with different test settings.
* [oracle.rs](oracle.rs) is the independent reference check for the current increment. [exercise.rs](exercise.rs) runs against the extracted packages and the native clients. Source positions are zero-based. Performance comparisons in the notes count from one.
* [score.py](score.py) parses the original [six-bar study](../../../artifacts/how-long.md) and compares its twelve rows across both takes to the event data from the extracted client. [duos.py](duos.py) generates and decodes both MIDI files. The originals are retained with mt-rs Project09, arc03-dyadic-reading-frames/slice01-ordered-evidence/artifacts.
* [Independent review](../cdc-verification.md) records scope, methods and any limitations. Staging simulates local packaging while the provider awaits publication. It does not prove that a registry install works.

For Sol's independent check alone, from this directory with a complete offline Cargo cache run

~~~bash
bash independent.sh "$dm" 29e18aec828837c27ad007393bc532d0f360384b "$mt" 821d5e854f67ec9f2289cd4169c21d19714fa469
~~~

That command uses the repository variables defined above, a temporary export of the two exact commits, and [the same oracle](oracle.rs). Its checks are finite-domain computations. They neither rank possible listening experiences nor infer sustain from pitch classes.
