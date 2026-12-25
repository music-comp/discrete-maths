# Slice01 independent verification · discrete-maths

> **Archive note from the coordinator.** The review below uses the original temporary workspace names. The paths under sol and final, including relative paths to logs, refer to that run. The name slice-verify.md denotes the present cdc-verification.md. See [results](artifacts/results.md) and [tested replay instructions](artifacts/README.md) for the durable evidence and the independent clients.

Sol, 25 December 2026. **Slice implementation and local delivery review pass. All four rows are done with reproduced or reconciled evidence.** This is slice review, not the integrated Arc04 gate or acceptance of later work.

Reviewed provider `1bfa7ed4e06366917add1433532d7e6c285614d9` against `5be77b7b7c152044044c8aa820a12455f922ac6e`, paired with adopter `20208ff39f0d3c8e5981d9ac38ea552891f9ca47`. Read both projects' arc and slice contracts/ledgers, all initial and iteration01/02 prompts, changed provider source/tests/README and adopter source/docs diffs, and relevant callers. No implementation or canonical edits by this reviewer.

## Row dispositions

| Row | Independent disposition | Evidence and limits |
|---|---|---|
| DS01 | Done. Independently reproduced | `../oracle-final-1.91.log`. 179,080 cases covering periods 1..64 and sampled limiting odd/even periods through u32::MAX, both half-turn conventions, endpoint reconstruction, zero/first-invalid/second-invalid priority. Expected answer selects the minimum absolute member among three integer lifts, independently of provider forward_distance. |
| DS02 | Done. Independently reproduced | The same oracle checks non-Clone labels, overlapping images, repeated labels/images/queries, omitted empty/shadowed classes, first-admission bucket order, missing/empty/nonconstant invariants. Actual 14 musical classes have expected cardinalities and BaseSpace degrees. A merged Q777/Q767 class rejects a nonconstant degree. Equal-degree Q777/Q787 remain distinct. The constructor is called once per supplied representative. Lookup and classification do not regenerate images. |
| DS03 | Done. Independently reproduced | The same oracle checks non-Clone state/error types, exact initial/intermediate trace, empty word without operation call, first/late failure indices, original typed error, Display and downcast source, observable suffix suppression. `../provider-release.log` also reproduces all three committed finite_actions tests in release mode. |
| DS04 | Done. Reconciled | Sol focused reruns plus inspection of root's complete final 1.91, 1.95 and 1.101 matrix, package provenance, exact regression transcripts, docs and coverage. See Final delivery reconciliation. The separate unpatched registry failure is recorded as an external delivery limit. |

## Reproduction and review

Run `bash sol/replay.sh 1bfa7ed4e06366917add1433532d7e6c285614d9 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 1.91.0` from the retained review root. The script takes exact Git archives from sibling private clones and uses Sol-only Cargo home, target and scoped patch. Only registry index/cache were copied into the private home. Oracle SHA256 is `f485fb84709e4d7b14386698f32a546290f121393b31cee8b7f0a9786f43da27`. `oracle-final-1.91.log` records exact revisions and success. Supplemental provider commands are `cargo +1.91.0 test --locked --offline --release --test finite_actions` and `cargo +1.91.0 test --locked --offline --doc`, using `sol/provider` and `sol/provider-target`.

Core review found no blocking algorithmic issue. The expects guard internal invariants established by the retained initial trace and canonical musical catalogue. Recoverable cyclic and operation errors remain typed Results. No unsafe/concurrency/manifest/lock/version change is introduced. First-label ownership and repeated-label merging are documented separately from the extra assumptions needed for true orbit classes. The default classifier builds only the image catalogue, while degree calculation separately builds the real graph once. No recursive initialisation was found.

## Final delivery reconciliation

Root executed the complete final matrix, and Sol independently inspected the final logs and their scratch evidence roots. This complements Sol's own focused reruns and does not claim a second personal execution of the entire matrix. Only final exact-pair results were used for this reconciliation. `../../final/1.91.0.proof` and `../../final/stable.proof` both end with `Arc04 replay passed`. Their provider, adopter and package logs show Rust 1.91.0 and installed stable 1.95.0. `../../final/1.101.0.proof` records Rust 1.101.0 and ends with `Current stable passed` after the native checks and clients.

The provider passes 66 all-feature tests including doctests. Its optimised total is 43 on 1.91 and 1.95, and 44 on 1.101 because the latter also includes the unit test. Workspace and library feature matrices, format, denied-warning Clippy and rustdoc pass. Both staged package runs finish with exit 0. Sol independently compared all 88 packaged Rust source files across the provider, music library and CLI with their archived sources on both staged runs. Every file matches. Extracted client and CLI metadata resolve the extracted provider and adopter, rather than a source checkout.

Stable provider coverage reports 95.48% lines and 95.37% regions. The workspace run including the scoped provider reports 96.37% lines and 96.12% regions. The retained diagnostic pass identifies seven provider-profile mismatches, all in petgraph, hashbrown or foldhash dependency symbols. It reports no workspace mismatch. This limitation is disclosed rather than treating the dependency warning as missing product coverage.

The 21,457-line comparison transcript has SHA256 `8151ab4bb6b495775d8cbba2f172bfc05dc85e98af297fd1276db7502f8d96f7` on both baselines and candidates, including the native 1.101 run. Sol recomputed the ordered-dyad and CLI transcript hashes and confirmed exact baseline/candidate equality on both archived runs. README and guide clients, previous dyad, held-route and reading-frame checks, staged actions and MIDI checks all complete successfully. The final proof oracle bytes match Sol's frozen checksum.

The separate unpatched result in `../../final/registry` names the final adopter and returns Make exit 2 with Cargo 101 because crates.io has no matching `music-comp-discrete-maths`. Local delivery with the scoped provider is verified. Registry-only delivery remains open until an authorised publication, and no publication is required or claimed for this local slice.

## Findings and closure

Iteration01 replaced provider `11a94b078e12a4578a882464fcd2eb46470538cf` with the reviewed provider after root requested the missing one-orbit-per-label premise, short-circuit/cost wording and Errors documentation. These documentation-only corrections were inspected. Iteration02 repaired the adopter guide's shifted source anchor. Provider bytes stayed frozen. Earlier oracle failure from a reviewer-authored unsupported Chord ToString call was corrected before the final oracle. It was not a product defect.

## Verification bubble-up

The slice delivers the general operations and their actual paired adoption within the specified boundary. No geometry, fibres, candidate search, new musical rule or later arc was added. No scope drop or structural arc-plan change was identified. DS01–04 and paired MS01–04 now have complete slice-level verification. No unresolved finding remains, and this slice is ready for root's canonical local integration and closing records. Root owns canonical records, local integration and the full matrix. A fresh context owns the subsequent integrated arc review. No remote write is authorised by this report.
