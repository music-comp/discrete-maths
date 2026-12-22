# CDC independent verification · Slice 02

**Verdict — accepted source-adoption candidate, 2026-12-22.** CDC `/root/cdc`, selected GPT-6.1 Sol High, independently reviewed CC `/root/cc` GPT-6 Luna High. Initial assignment at `7c32931daf198113e9329425c5b1196e1d27a78f`; refinement 01 at `545ec5f657ffffee2f11c73862ef6498710b773b`. Provider `cf645966426b5dd5fd81d038263c5b50729db2e5`, `release/0.1.x`; adopter `dbd48798122e05040bf69a40ab383f2eb416f09f`, `project01/discrete-maths-arc01`, base `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`. Both clean. No CDC source repair. Ten-file diff read in full; only development documentation differs between initial implementation `717b519`, self-correction `21b2225` and final refinement `dbd4879`.

## Independent execution and correction history

CDC scratch `/private/tmp/cdc-discrete-s02-r41wk7cs`, distinct from CC scratch `/private/tmp/discrete-maths-cc-s02-luOFBLnx`. Selected stable rustc/Cargo 1.95.0; exact rustc/Cargo 1.91.0. Provider metadata and normal tree resolve the actual accepted provider manifest, version 0.1.0, source None and zero dependencies. Library manifest stays version-only; lock diff adds only the local provider package and mt dependency edge.

`gate-03.log` through `gate-12.log` independently pass the complete ten-invocation matrix: stable and +1.91.0 workspace all-features, plus isolated mt no-default/no feature, midi, serde and midi+serde, all `--locked`, retaining integration and doc tests. This run began on 717b519 and completed across doc-only follow-ups; all Rust/manifests/lock inputs are byte-identical at dbd4879. Acceptance retains those fresh independent results for unchanged inputs. Workspace all-feature runs include 107 library units, 86 coverage-target tests, 765 integration tests, 47 CLI units, 18 CLI integrations and 55 doctests.

Original wrapper-only native lint and coverage independently failed with missing-provider resolution in nested Cargo (`gate-13.log`, `gate-15.log`, exits 2); docs passed. These corroborate CC's original failures and are not erased by retry. The corrected disposable Cargo-home route independently passes `make lint`, `make docs` and `make coverage-check`, logs `native-lint.log`, `native-docs.log`, `native-coverage-check.log`; all exit 0. Line population is 7761 with 267 missed: 7494 covered, 96.56%, above native 90%. Regions/functions are different populations and are not substituted.

CDC then extracted and executed the **final committed documentation's complete subshell block**, substituting only the actual provider path, on dbd4879. `documented-route.sh` and `documented-route.log` record metadata/tree, fmt, full stable workspace tests, all three Make targets and exact 1.91.0 workspace tests, all exit 0. This is separate from the first isolated-home native run. The documented scratch is `tmp.nf63ATmq0y` under CDC root; its metadata identifies the actual accepted provider manifest. Post-block CARGO_HOME and PATH equal the captured parent values. Source/lock remain clean; shell exports ended with the subshell.

Four baseline/candidate CLI commands were rebuilt from a Git-archived f56c915 baseline and actual candidate with separate targets: D3 A3 G4 C5 identification, MIDI 50,57,67,72 identification, Q777 modes and `oth verify`. All exit 0; each stdout is byte-identical. Verification explicitly prints known Q777/Q877 [2,2,3,5] collision, uniqueness did not pass, and fiber-mode PASS. The baseline is not a candidate substitute.

Clean unpatched native package checks were run with no patch/home wrapper. The offline attempt fails (exit 2) with missing provider plus the offline reminder. Normal-index escalated attempts, including the final clean dbd4879 after documented-route execution, fail (make 2 / Cargo 101) with **no matching package named music-comp-discrete-maths in crates.io index** (`unpatched-online.log`, `unpatched-final.log`). These are real release-gate failures. Source adoption acceptance does not claim registry packaging or release success; Slice 04 owns faithful staged proof and future release requires provider availability and a registry lock. No remote mutation/publication occurred.

## Row walk

| Row | Disposition / strength | Independent evidence |
|---|---|---|
| S01 | done, reproduced | Exact ten-path allowlist, clean reserved branch/HEAD, provider unchanged; protected owner worktree not written. |
| S02 | done, reconciled | Complete metadata/tree and deliberate five-line lock delta identify cf645966 through the supplied local patch. |
| S03 | done, reproduced | Parser code preserves token/cardinality/order/root/pattern flow; literal major, B wrap, equality [12], ordered [7,7,7], malformed token/comma and short inputs pass. |
| S04 | done, reproduced | One crate-private PcChord cyclic_steps checks/widens/narrows under constructor/Serde invariants; both OTH sites delegate, old formulas absent. |
| S05 | done, reproduced | Separate one-pulse walk for all 495 sorted sets in each path, all 24 permutations per constructor set (11880); exact expected wraps. |
| S06 | done, reproduced | Constructor range-before-duplicate/cardinality tests and full valid/corrupt wire tests pass; private representation and strict wire checks unchanged. |
| S07 | done, reproduced | Existing mode totals/Q777/Q686/fiber tests and exact known collision pass. No broad verification-success exemption. |
| S08 | done, reproduced | Four independently rebuilt baseline/candidate CLI stdout comparisons are byte-equal, including both D-bass routes. |
| S09 | done, reproduced | Full stable/MSRV feature matrix; corrected native lint/docs and 96.56% line coverage; final exact documented block also passes. Failed wrapper route preserved separately. |
| S10 | done, reproduced | Actual final unpatched normal-index failure demonstrated and labelled pending release gate; staged and registry release claims remain separate. |
| S11 | done, reproduced | Complete final doc executed; parent environment restored. CY-GAP/CY-STEPS provenance and direct use/removal map checked against actual source/history; source notices from accepted provider unchanged. |
| S12 | done, reproduced | Initial plus refinement intake/readback and CC report account for all twelve rows, source identities, actual failures and scope. CDC close and retrospective complete. |

## Bubble-up and limitations

12 opening rows, 12 CC attestations and 12 independent dispositions; no silent drop or open slice row. Two unique operations at three original production sites are the valid extraction accounting, not three independent library algorithms. Musical policy and the candidate development lock remain local. No durable artifact was needed beyond the source documentation and canonical close records; scratch evidence stays temporary.

The original author recipe was defective in its tool-inheritance assumption. Refinement 01 repairs documentation/reproduction only; no mathematical behavior or approved contract changed. Arc plan must record the reusable disposable-home route before subsequent slices; four-slice capability and scope remain sound. Provider 0.1.0 remains unpublished, staged final-pair proof remains for Slice 04 and hosted platform CI was not run. The separate manager's larger custom parity/staging observations are not relabelled as CDC reproduction. Arc composition and project acceptance remain distinct gates.
