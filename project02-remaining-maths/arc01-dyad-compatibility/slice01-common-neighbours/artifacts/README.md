# Replay the first paired arc

Use sibling clones with both release commits and the two planning branches checked out in their standard worktrees. The source checkouts can be on any branch. The script reads exact Git objects, exports fresh trees, and creates private Cargo homes and targets. No real checkout is patched. Use Bash, Git, make, tar, Python with tomllib and tarfile.data_filter, shasum and the two Rust toolchains with Clippy and rustfmt. Coverage on stable requires cargo-llvm-cov and llvm-tools. Run from this directory.

~~~bash
dm="$HOME/lab/music-comp/discrete-maths"
mt="$HOME/lab/music-comp/mt-rs"
set -o pipefail
for tc in 1.91.0 stable; do
    export RUSTUP_TOOLCHAIN="$tc"
    export COVERAGE=no
    if [[ $tc == stable ]]; then export COVERAGE=yes; fi
    log=$(mktemp)
    bash replay.sh "$dm" "$mt" "$dm/.worktrees/planning" "$mt/.worktrees/planning" | tee "$log" || exit 1
    before=$(awk '/^Verification directory/{print $3;exit}' "$log")
    provider=$(awk '/^Verification directory/{if (++n==2) print $3}' "$log")
    after=$(awk '/^Verification directory/{v=$3}END{print v}' "$log")
    bash independent.sh "$before" "$after" || exit 1
    if [[ $tc == stable ]]; then
        python3 diagnostics.py "$provider/target/llvm-cov-target"
        python3 diagnostics.py "$after/target/llvm-cov-target"
    fi
done
~~~

The preparation above defaults to ordinary dependency fetching. For the offline run used here, export REPLAY_CACHE="$HOME/.cargo" first with a complete index and crate cache. Keep enough scratch space for separate builds. Incomplete toolchains, cache failures or unresolved dependencies are infrastructure failures and should remain visible.

## What the checks measure

- [replay.sh](replay.sh) fixes both before and after revisions and runs native checks alongside package staging. It prints temporary evidence locations. [gates.sh](gates.sh) checks metadata, lock, documentation fences, the three Project02 research transcripts, every four-class input to the earlier Project08 dyad comparison, four CLI invocations, and the native test, lint, documentation, release integration and coverage checks.
- [independent.sh](independent.sh) reruns rustfmt-formatted copies of Sol's independent programs against those same locked builds. [graph-check.rs](graph-check.rs) constructs noisy edge input and checks an independent binary matrix. [public-check.rs](public-check.rs) considers every four-element subset, searches permutations in lexical order for the first legal generator and checks the complete public graph. [legacy-baseline.rs](legacy-baseline.rs) compares directed spelling families including the two tritone interpretations. Those 72 forms have a different denominator from 30 unordered vertices.
- Project01 Arc07's stage-packages.sh operates on immutable revisions. It stages versioned local paths only in disposable manifests, compares archive members and dependency checksums, resolves extracted clients, and compares four packaged CLI results with source. [extracted.sh](extracted.sh) adds the new [sextet client](client.rs) and checks its actual manifest paths. The extracted crates are local candidates. Registry installation and real publication are separate.
- [diagnostics.py](diagnostics.py) inspects the retained profile with its matching LLVM tools. The script lists affected functions so coverage warnings can be distinguished from failed tests or missing application measurements.

These programmes belong to Project02 and its paired Project09. The original research files and earlier project gates retain their original pins. No project-wide acceptance follows from this replay.

The arc reviewer supplied [compose.rs](compose.rs) as a separate test of the integrated pair. It reconstructs a provider graph from public chord edges, checks all 900 intersections, then reconciles parent families and ranked lineages. The independent script runs it last.
