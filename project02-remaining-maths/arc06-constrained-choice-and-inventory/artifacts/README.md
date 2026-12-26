# Checking the two libraries together

[Independent review](../cdc-verification.md) · [Rust source](composition.rs) · [Full replay instructions](../slice01-constrained-choice/artifacts/README.md)

Run the candidate step of the full replay with the exact provider and adopter revisions in the [matrix](../slice01-constrained-choice/artifacts/results.md). That step creates a standalone Cargo client with both libraries as dependencies. The following commands assume its output directory is called `candidate` and this directory is beside it as `artifacts`.

```text
cp artifacts/composition.rs candidate/client/src/bin/composition.rs
CARGO_HOME="$PWD/candidate/home" CARGO_TARGET_DIR="$PWD/candidate/target" cargo run --release --locked --offline --manifest-path candidate/client/Cargo.toml --bin composition
```

The program checks the public interfaces without access to either library’s private functions. An assertion failure identifies a disagreement with the independently constructed answer.

## Reading the result

The probe checks all 12 pitch-class groups and 19 playable candidate lists. It then takes the lowest adjacent pair of playable targets in each search and enumerates every pair of voicings. The expected order comes from direct movement sums and the original list positions. Six choices of K per search include a cut inside a tie.

| Search | Top notes in MIDI | Pairs | Tied minima |
|---|---|---:|---:|
| Quintal | 18 and 19 | 52 | 4 |
| Quartal | 13 and 14 | 372 | 12 |
| Both | 13 and 14 | 372 | 12 |

The 796 pairs are observations across searches. At MIDI 13 and 14 the combined search has the same answers as the quartal search. The quintal placements do not yet fit. As a musical check, the two leading harmonisations of A C D G A must share total movement 22 and differ only in the oboe under C.
