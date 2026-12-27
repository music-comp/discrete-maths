# Arc04 · What does a route do?

**Closed locally on 27 December 2026.** [Independent review](cdc-verification.md) · [Composition ledger](ledger.md) · [Retrospective](cdc-retrospective.md) · [Slice close](slice01-checked-connections/closing-report.md)

Two routes start at C3 G3 D4 A4 and end on the same four pitch classes. Carry the three common tones at every step and the first route ends one scalar step above the second. Carry the local rank instead and the two routes land on exactly the same state. [Two Doors](slice01-checked-connections/artifacts/two-doors.mid) lets the listener compare those rules. The [guide](slice01-checked-connections/artifacts/README.md) gives the notes, the moment to listen for and the replay commands.

The sole implementation slice delivered the full planned capability. The fresh Sol High reviewer accepted A1–A4 against the integrated tree and planning cutoff `7dbc75c`.

## Evidence against the arc plan

- **A1** · The [independent slice review](slice01-checked-connections/cdc-verification.md) covered S1–S6. The reviewed implementation `9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065` with tree `2414042d1bdb9f9aa7c3daa3b757a7d93bd46550` was integrated by local fast-forward from 1e9b57e. The public `transport::Connection` borrows Graph and Projection. It checks one map per arc, inverse consistency and compatible sizes, then supports walk, join, lift and comparison at the common target. It reuses petgraph-backed topology without a new traversal or dependency.
- **A2** · [The packaged client](slice01-checked-connections/artifacts/catalogue.rs) reconstructed all 600 edges on 228 pitch sets from mt-rs 0.8.0. Each rule passed 9,600 directed lift checks. For common-tone carry each physical move costs exactly one semitone and has the correct endpoint, a unique same-family match, exact reverse and compatibility with scalar successor.
- **A3** · The ascending and descending routes gave [48,56,65,71] and [47,53,60,68]. The target comparison is one successor in each four-state family, with all eight starts checked. Index preservation gives the identity. Reversals, invalid joins, backtracking and empty walks were checked separately. All 49 physical rows of *Four Returns* matched. The finite state returns to its start while the quartet rises one common octave. [The slice oracle](slice01-checked-connections/artifacts/independent.rs) traced 1,853 walks and 11,731 joins. The [independent arc oracle](slice01-checked-connections/artifacts/arc-probe.rs) checked 32,563 shared-target comparisons under separate relabellings.
- **A4** · [Both package matrices](slice01-checked-connections/artifacts/matrix.rs) passed 70 tests plus 28 rustdoc examples in each profile, 24 external README examples per compiler, formatting, Clippy, docs and 13 package byte comparisons. Stable 1.101.0 and Rust 1.91.0 produced identical quartet bytes from their respective client outputs. The fresh reviewer also ran the catalogue and arc probe with both crates unpacked and the same candidate mathematics dependency throughout. A separate downstream replay on stable passed all 1,131 mt-rs tests with the unpacked package substituted. No changes to mt-rs, package version or dependency graph were needed.

## Bubble-up to Project03

GF05 and GF06 have reproducible local evidence. Keep both open in the [project ledger](../ledger.md) for a final-candidate replay. The comparison uses the target's coordinates. No calculation of a complete holonomy subgroup follows from this pair of walks. The roadmap still places fundamental cycles, integral coordinates and changes of frame in Arc05. No capability was removed or deferred. No unresolved correctness findings or changes to the project plan's scope.

The [GitHub run](https://github.com/music-comp/discrete-maths/actions/runs/52143545244) covers the pushed Arc03 release revision. This close adds local commits only. Autonomous authority ends here.
