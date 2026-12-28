# Arc03 · Independent composition verification

**Accept A1–A5 locally.** Sol, fresh independent arc reviewer, context `/root/gate53`, 28 December 2026. This context neither implemented the source nor assembled its slice/arc closure. No blocking finding or unresolved Arc03 omission.

Reviewed source `5b3152b6b2e8106d32ba92b1be94a692fd15cd41`, tree `796a6f4c5c4c437537346570e693586a15bb00eb`, against `a17134e00fb9541e9b764e50a967cb34a250bb87`. Read both AGENTS, Project05/Arc03 plans and ledgers, DM-08, the issued slice assignment, all six changed files, surrounding finite/integer/search contracts and public fixtures. Planning evidence began at `40971612bb653fb7be5db07803a6cd22d7e76366`; the final registered replay used the corrected oracle at `3875abc84fdf4ae23281a0013fb461c1d20fd7e0`. Reconciled accepted slice records at `936e7464cc6db1f2080ff5dcf5448332eac63e50`, the coordinator's final on-disk arc closing report and proposed five-row arc ledger.

## Independent reproduction

Compiled the archived Rust matrix and both replay drivers, then ran matrix → Arc02 replay → Arc03 replay against separate clean-source distributions on **stable 1.101.0** and **Rust 1.91.0**, offline with private targets. Repeated the final Arc03 replay on both compilers after the oracle's explicit i64 annotations. Every command completed successfully. Each replay exercises debug and release. This was actual public API execution against unpacked crates; no production edits, staging, commits, remote actions or further delegation.

Fresh receipts are in `/private/tmp/dm05a3.5gV12fF8/gate/`: `stable-matrix.log`, `msrv-matrix.log`, both `*-replay2.log`, and both `*-replay3-final.log`. The two archive SHA-256 digests are:

| Compiler | `music-comp-discrete-maths-0.1.0.crate` |
|---|---|
| 1.101.0 | `55ee0863a922643c22cc654f3f49602b6953e2e52cf326155b79664c986d58b0` |
| 1.91.0 | `9e84cd0f8061eb238cc0c799d424981c88cb386cac5dadc9690aa34c3cee3d5e` |

Both archives identify the reviewed commit. The matrix byte-compares their source, tests, examples, README, licence, notice and original manifest to the checkout. Distinct archive hashes do not imply identical archive bytes; verified payloads and source provenance agree.

## Row decisions

| Row | Verdict and evidence |
|---|---|
| A1 | **done, reconciled.** One planned slice, one issued assignment, S1–S6 independently accepted by the separate slice reviewer, author return, verification and retrospective all agree on this source. The MSRV correction affected two oracle closure annotations only, and its initial failure is retained. No missing slice, undisclosed production correction or structural plan change. |
| A2 | **done, reproduced.** The actual comparison maps `[47,53,60,68]` to `[48,56,65,71]`; retracing gives `[48,55,62,69]` without it and `[50,57,67,72]` with it. The latter two raised tuples equal direct scalar successors. The literal three-rank oracle supplies noncommuting, nonzero-offset wrong-order controls and all paths through depth four. Rebase, reframe and their combination reconstruct physical motion, including intermediate states; rank-fixing cancellation and rank-changing counterexamples hold. Each oracle run reports 36,450 algebra/coordinate assertions, plus explicit shape and signed-boundary cases. |
| A3 | **done, reproduced.** The shipped 228-set seeds expand into eight ranks. All 9,600 directed carries, their reverses and finite projections agree with direct physical motion; precisely 290 directed edges have varying offsets in this convention. The named edge has `[1,2,3,0]` / `[0,0,0,1]`. All 373 fundamental walks satisfy 2,984 signed rank/carry predictions and transformed-coordinate checks. Finite groups have orders four and one; all 64 rank transporter queries preserve families. Zero/four laps share the finite identity and have offsets zero/+1, respectively. Earlier full catalogue replay also reproduces 51,984 T/I queries and all 5,472 witnesses. |
| A4 | **done, reproduced.** Independent literal adjacency plus Floyd–Warshall agrees on 4,950 complete-state distance queries across three policies. Returned routes are checked against literal transitions. Boundary controls distinguish invalid endpoints, interior pruning, deliberate blocking, selected-coordinate overflow, complete unreachability and discovery-limit exhaustion, including early goal/error order and unrelated-rank overflow. The full catalogue reaches the satisfied finite/registered goal in zero moves, successor in 12 and octave in 48. Each ascent adds one to total pitch, proving matching lower bounds. Reversed base tie order preserves the 48-edge minimum but changes every one of the 47 interior arrivals: only endpoints coincide, with no internal registered overlap. |
| A5 | **done, reproduced/reconciled.** Both full matrices pass formatting, warning-denied Clippy, all debug/release suites, 34 rustdoc tests, warning-denied docs, package checks and 30 external README examples. Earlier integer/transporter clients and the borrowed `connection()` lifetime and legacy finite callback global-ID contracts pass. Four Returns output matches its 563-byte baseline from source and archive; all 49 tuples and final `[60,67,74,81]` replay correctly. Debug/release performances match byte-for-byte. Git confirms unchanged archived examples, score/MIDI, manifest/lockfile, CI and attribution. Public operations remain generic, petgraph remains the sole production BFS, and the manifest introduces no consumer dependency. The provider handoff correctly distinguishes local ranks, global IDs, target base IDs, coordinate policies and failure meanings. |

## Omissions and limits

The sole slice and all five arc obligations are accounted for. Source remains clean at the exact reviewed pin. The arc closing report's composition claims agree with the runs above; its project bubble-up does not replace final integrated project review. DM-09/D3 reconciliation, acoustics integration checks, project ledger closure and Duncan's acceptance remain with Project05. Consumer facade, spelling/ranges and Borrowed Step quartet remain with Project11. No claim of hosted Arc03 CI, registry publication, mt-rs adoption, musical preference, unique shortest route or arbitrary infinite-group classification.

This review establishes the specified finite fixtures and checked public contracts, not an exhaustive proof for every possible client input. Independent execution reused inspected archived Rust drivers/oracles; the small-space reference uses literal arithmetic and Floyd–Warshall rather than production BFS. Coordinator-only mt-rs control runs are not represented as fresh executions by this reviewer. Durable filing of this review and its receipts remains the coordinator's integration action.

**Signed: Sol · fresh independent Arc03 composition reviewer · `/root/gate53`.**
