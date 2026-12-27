# Arc06 · Can we compose a specified return?

[Plan and history](arc-plan.md) · [Ledger](ledger.md) · [Independent composition review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## A1 · Local acceptance

**Delivered.** A caller can request a shortest route to an exact lifted state with directional constraints and a discovery ceiling. The packaged example uses that capability to reach the successor of an opening quintal voicing. It also reproduces *Four Returns* by lifting the original base lap, preserving the four players and their registers.

| Accepted slice | Source | Planning close |
|---|---|---|
| [Lifted search](slice01-lifted-search/closing-report.md) | `6dc7766076ff6163e7202d4c8d27982e9f541510` | `a2a1cfb13d6ee56fcf203dbc3a83f25c3b4c4435` |
| [Four Returns](slice02-four-returns/closing-report.md) | `9c5ac78a19640b1cc5a3d558245a2349b178c81c` | `f4644f56833fccd394598f2ae1fcf240855e0dd8` |

The coordinator fast-forwarded both independently accepted source commits on release/0.2.x from `b89813004f74d7bc9545d4ac2ac99f9d99b31c78`. The final tree is `4ea2b93ae2221a6b2ed2dc4a7741196bcdfe539c`. A fresh reviewer inspected the combined diff and ran separate package checks and public clients. Both slices delivered their planned scope. The [plan history](arc-plan.md#version-history) records the one carried README refinement, completed in Slice02. The [hosted run](https://github.com/music-comp/discrete-maths/actions/runs/52153877260) covers the Arc05 base. The new commits were verified locally.

## A2 · What the search proves

Search follows actual connection maps and takes one step per base edge. The position is a global fibre state or a pair of that state and an ordered caller value. A policy can exclude a direction, reject an out-of-range position or record accumulated register. The result includes both ends. Complete exhaustion returns no path. Reaching a discovery ceiling before the answer gives a typed error. The cap includes the start and newly discovered goal.

The implementation supplies implicit neighbours and parent records to petgraph BFS. A simple triangle can advance the register each lap while its projected state repeats. Searching only the base or only the finite state would conflate distinct requested endpoints. The independently constructed small-graph oracle completed 466,560 finite and 13,824 augmented comparisons per compiler. An additional client checks two registered laps over a nonconsecutively numbered triangle and an early goal with remaining neighbours.

## A3 · How many ascents?

The distance from the opening set back to itself is zero. The ordered target requires rises of 2, 2, 5 and 3 semitones. Search attains twelve legal moves. The common-octave target takes 48 moves even though the finite start and end IDs coincide.

The [counting study](slice02-four-returns/artifacts/README.md) enumerates all 166,320 orders of moves and finds 30,988 legal ascents. Removing all eleven intermediate pitch-class sets from the original lap still leaves 8,433. Two different shortest routes underpin [The Other Stair](slice01-lifted-search/artifacts/README.md). A separate dynamic program on ordered pitches and a directed base-walk count agree at twelve and 48 moves. Those counts depend on the selected catalogue and movement rule.

## A4 · Play and inspect

From the source or unpacked package run `cargo run --locked --example four_returns`. Its input data are the two representatives per set from mt-rs 0.8.0, the [original transcript](../../artifacts/four-returns/walk.txt) and [performance](../../artifacts/four-returns/Four-returns.mid) from Duncan McGreggor and Sofie's OTH investigation. The crate itself has no mt-rs dependency.

The example applies a computed pitch-class permutation to {0,2,5,7} to reach {0,2,7,9}. A family section gives C3 G3 D4 A4 and the four-cycle gives D3 A3 G4 C5. The two midpoint arrivals are (48,56,65,71) and (47,53,60,68). One target-scale step relates them. The graph checks cover 600 edges, 9,600 directed state transfers, 227 tree edges and 373 fundamental returns. Common-tone transport generates four simultaneous rotations. Index-preserving transport gives only identity. The example verifies the signed-turn prediction and the tree relabelling before requesting the registered target.

The separate performance replay takes the registered opening through the chosen base lap four times. It checks all 49 tuples, the bass C–D–G–A–C and the final (60,67,74,81). The original Rust MIDI reader matched 13 note attacks per instrument, release pairing and track lengths. Both compilers reproduced the original inputs and generated identical MIDI for the companion study.

## A5 · Distribution and handoff

Stable 1.101.0 and 1.91.0 each passed formatting, warnings-denied Clippy and documentation, debug and release (114 per profile including 31 rustdoc tests), package checks, unpacked builds, 27 external README tests and matching example output. A separate release-mode invocation on the integrated worktree from an external directory produced the same output. The release CI list includes the search suite and the example runs in both jobs. The dependency set, lockfile, version, licence and notices are unchanged. Archive SHA-256 values for these local builds follow.

| Compiler | Archive SHA-256 |
|---|---|
| stable 1.101.0 | `8216fb33ed5d79c4227281d02fb10a5f024cdb1daf32ae82aca12b11289f3507` |
| 1.91.0 | `37cff36ed3c7c4436531d9f14693e8d7596f2aca88cd48fa8c5c4007efe3b94d` |

The archive listings differ in timestamps for the VCS record, generated manifest and lockfile. All 45 unpacked files compare byte-for-byte equal. A disposable mt-rs export at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`, tree `74618262c8649eb656856eac8da0a26451c98f13`, resolved the stable 0.1.0 candidate by path. Locked metadata, the lockfile and the inverse tree verified one provider. Its 0.8.0 workspace passed 1,131 tests on stable with none ignored.

The [reproduction guide](slice02-four-returns/artifacts/README.md#package-replay) identifies the durable Rust clients and fixtures. Temporary build trees and logs are supplementary. The [original project ledger](../ledger.md) remains open for final-candidate reproduction and Duncan's project decision. This arc supplies GF10 and supporting evidence for GF11–14. GF15–16 still require project review. No publication, migration or acoustics implementation is part of this close.
