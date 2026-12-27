# Arc05 · What survives relabelling?

[Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Play The Hinge](slice02-holonomy-and-frames/artifacts/the-hinge.mid)

## A1 · Local delivery

From `9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065` on release/0.2.x, the coordinator fast-forwarded the reviewed commits in sequence. Each child has its own implementation account, independent CDC verification, retrospective and executable evidence.

| Slice | Release pin | Planning close |
|---|---|---|
| [Basis](slice01-cycle-basis/closing-report.md) | `9650d59878008cd2d9f10ef606453260025c14fe` | `8ef22a266b3a2c7fa65fcb21dca8a07b64451042` |
| [Holonomy](slice02-holonomy-and-frames/closing-report.md) | `b89813004f74d7bc9545d4ac2ac99f9d99b31c78` | `21636a507040dea9c22a4dc43b5ee5ac8ac5f9ce` |

The integrated tree is `678847ceef949ae68d6c77cce57aef814fb7378a`. A separate Sol reviewer tested the combined result against the original arc ledger. Both slices and A1–A5 passed. The [last hosted run](https://github.com/music-comp/discrete-maths/actions/runs/52148402320) covers the Arc04 base. Arc05 acceptance is local. Version, dependency set, licence, credits and mt-rs are unchanged.

## A2 · The same lap in two bases

The connected mt-rs graph has 228 vertices and 600 undirected edges. A spanning tree uses 227 of them. Each remaining edge supplies a walk out from the root, across that edge once and back along the tree. Its signed counts on the 373 remaining edges form a unit vector. Subtract those contributions from any circulation and only a circulation on a tree can remain. Removing leaves proves that residual is zero. The [basis client](slice01-cycle-basis/artifacts/README.md) checks all 373 vectors in each tree, repeated laps, reversals and reconstruction. The independent client covers disconnected graphs, isolates and cancellation near the i64 limits.

## A3 · One rotation shared by two families

For every directed move the common-tone client measures the semitone gained or lost. A closed walk has a total divisible by twelve. Divide by twelve and reduce modulo four to predict the number of scalar successor steps in each family. The [catalogue](slice02-holonomy-and-frames/artifacts/catalogue2.rs) checks those predictions against actual permutation products and verifies the inverse on the reversed walks.

| Tree root | −1 turn | 0 turns | +1 turn | Nonidentity | Common-tone group order | Fixed-index group order |
|---|---:|---:|---:|---:|---:|---:|
| 27, opening | 2 | 315 | 56 | 58 | 4 | 1 |
| 71, midpoint | 6 | 327 | 40 | 46 | 4 | 1 |

The 373 walks depend on the tree. Both sets generate precisely the simultaneous rotations of the quintal and quartal four-state families. In these coordinates the group is the diagonal copy of C₄ inside C₄ × C₄. The fixed-index rule returns every voicing to its own rank. A lap of [Four Returns](../../artifacts/four-returns/README.md) generates the common-tone group. Four laps restore the rank and raise the physical voices an octave.

## A4 · When order matters

The catalogue client changes origins separately at each chord, makes both directions of each tree edge identity and transports the group between base points. On commuting rotations a wrong order of conjugation can go undetected. The [independent four-sheet example](slice02-holonomy-and-frames/artifacts/arc-probe.rs) moves between two unequal copies of S₃ and checks which sheet is fixed. The [three-state score](slice02-holonomy-and-frames/artifacts/README.md) makes the distinction playable. Its second pass has zero net traversals on every edge, yet the home bass moves from C to D. Its two exchanges are compositional choices. They do not describe the common-tone rule.

## A5 · Distribution and compatibility

From the clean final commit, the coordinator ran the [source and distribution checks](slice02-holonomy-and-frames/artifacts/README.md#run-the-experiment) independently on stable 1.101.0 and Rust 1.91.0. Each passed formatting, Clippy and rustdoc with warnings denied, 108 tests in each of debug and release including 30 doctests, packaging, unpacked build and 26 external README tests. The independent clients were rerun on the final package. The holonomy oracle found complete agreement for 22,252 based groups by enumerating reachable pairs of vertex and permutation.

In a second Cargo client with both maths and music distributions unpacked, the dependency tree resolved a single copy of the candidate. On both compilers all six programs passed and produced [byte-identical MIDI](slice02-holonomy-and-frames/artifacts/the-hinge.mid) with 204 verified attacks and releases. In a disposable export of mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`, the coordinator patched the registry path to the unpacked maths candidate, confirmed the dependency with Cargo tree and ran `cargo test --offline --locked --workspace --all-features` with that patch on stable. All 1,131 tests passed, none ignored.

The scratch directories, per-run command logs and review wrapper named in the verification notes describe the original run. The [replay guide](slice02-holonomy-and-frames/artifacts/README.md#run-the-experiment) and both sets of archived Rust clients carry the durable checks.

GF07–09 have local evidence for the final project replay. The [project ledger](../ledger.md) remains open. This closes the authorised arc. Arc06 awaits a separate kickoff.
