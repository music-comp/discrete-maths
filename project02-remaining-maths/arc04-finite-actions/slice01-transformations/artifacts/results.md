# Arc04 verification · 25 December 2026

[Reproduction](README.md) · [Slice review](../cdc-verification.md)

| Source | GitHub baseline | Local candidate |
|---|---|---|
| discrete-maths | 5be77b7b7c152044044c8aa820a12455f922ac6e | 1bfa7ed4e06366917add1433532d7e6c285614d9 |
| mt-rs | d8fb58e4e5c3e5a9a00e00102bd29ae1107118a4 | 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 |

Arc03 planning tips 1869144520bf8f671055143e2d1dbd21c668a214 and 382a2baed606b788352097f660b8bc058cd904f0 have no push workflows. The [initial provider check](https://github.com/music-comp/discrete-maths/actions/runs/51851624899) caught an unnecessary .get() when dividing by a nonzero width on Rust 1.101. Direct division passed MSRV, installed stable and 1.101. The matching pin was advanced. [Both provider jobs](https://github.com/music-comp/discrete-maths/actions/runs/51852174930) and [all six adopter jobs](https://github.com/music-comp/mt-rs/actions/runs/51852179058) passed on the corrected baseline. Verified both pairs of GitHub refs. Arc04 has local evidence only.

## Cross-checks

The external oracle uses widened arithmetic and independent adjacency counts. It passed with the new provider and unchanged adopter as a control, then against both new revisions. Coverage includes 179,080 signed distances with explicit tie choice, additional boundaries and validation errors, repeated labels, overlapping images, nonconstant classes, error sources and untouched suffixes. All 495 four-element sets and 228 × 24 legal images agree. The 14 classes have two orbits of six, six of twelve and six of twenty-four. Their degrees agree with direct one-semitone exchanges on every vertex. A common degree alone cannot identify a class.

The baseline client prints every image of all 495 sets, metadata, mixed-order groups, quartal and quintal fibre classes and spellings. Its transformation corpus comprises 35 written roots × 6 chord types × 40 words up to length three. There are 8,400 chain invocations including 5,460 rejected words and empty words on otherwise invalid inputs. Comparing debug traces preserves intermediate states. The independent oracle compares typed results too.

The study checks all eight additions to a pure stack. E and F each complete two relative triads. I₉ exchanges those completions and reverses the open traversal. The 24-second MIDI has twelve attacks in six parts. A reflected note answers each original note at the corresponding tick. Each sounding bar agrees with the verified client.

## Local delivery

All three Rust versions passed locked local checks. Each feature count is its own run, with shared tests repeated. The native tests, staged consumer and current-stable checks used separate build directories.

| Native result | 1.91.0 | 1.95.0 | 1.101.0 |
|---|---:|---:|---:|
| Provider all features including doctests | 66 | 66 | 66 |
| Provider optimised tests including finite actions | 43 | 43 | 44 |
| Workspace all features | 1,126 | 1,126 | 1,126 |
| Library default | 1,030 | 1,030 | 1,030 |
| No default features | 1,030 | 1,030 | 1,030 |
| MIDI | 1,036 | 1,036 | 1,036 |
| Serde | 1,052 | 1,052 | 1,052 |
| MIDI and Serde | 1,058 | 1,058 | 1,058 |

Format, Clippy and rustdoc passed. The provider's original release selection counts 38 tests, with two induced-subgraph and three action tests run separately on 1.91 and 1.95. Rust 1.101 also runs the provider unit test under optimisation. For a breakdown see the replay commands. The two library README clients, earlier guide examples, all historical dyad checks, held paths, reading frames and exercises passed. In addition to the existing 67 source links and 41 named declarations, [six links](anchors.py) into the changed files now check exact targets. The check rejected the former candidate's import at line 15. The final link goes to the Orbit declaration at line 25. Both archived older-toolchain runs and current stable used the final post-review pair.

* Comparison transcript, 21,457 lines, SHA-256 `8151ab4bb6b495775d8cbba2f172bfc05dc85e98af297fd1276db7502f8d96f7`.
* Ordered dyad regression, SHA-256 `df6ec3d38cadf7b1706478d4600b1e9fc334d8093afaf6234da4ae5a6c9ad6cd`.
* CLI regression, SHA-256 `d4927c0736b29485bec9a627d5588f43fce4b1e43b5faf1289bd85d017742894`.

On Rust 1.95 the provider reported 95.48% line coverage and 95.37% region coverage. The workspace run including the scoped provider reported 96.37% lines and 96.12% regions. The diagnostics export for the nine provider executables identified seven profile mismatches, all in petgraph, hashbrown and foldhash. The eleven workspace executables emitted no mismatch in the diagnostic pass.

Metadata and the four provider references agree with the exact paired source. On 1.91 and 1.95 the staged package checks verified the extracted 0.1.0 provider and 0.7.3 music library. The 1.101 native transcript also matches the baseline and all three MIDI files agree. Separately, make package-check on the unchanged final mt-rs archive with a fresh Cargo home and no patch returned Make exit 2, Cargo 101. The crates.io index has no matching music-comp-discrete-maths. Registry-only delivery remains open until publication. No version bump, tag or publication was made.
