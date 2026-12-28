# Sol · Slice01 independent CDC verification

**Accepted locally · 28 December 2026.** Reviewer: Sol, the assigned independent CDC context; implementer: Luna. Two contributors under the recorded Autonomous Mode authority. Reviewed assignment: `cc-prompt.md` at planning `9096dab158d0037ae14d6fd5e8df99ad9acec54d`. Source: `a17134e00fb9541e9b764e50a967cb34a250bb87`, tree `6c96922c4f21c062db694387c1f8660ec99bb946`; clean after integration. Both unpacked crates identify this source in `.cargo_vcs_info.json`.

Read both AGENTS, Project05/Arc02/slice plans and ledgers, DM-07, the complete three-file implementation diff, relevant full action/test passages, existing witness callers, and Luna's final return. Applied collaboration-framework 3.2 and rust-guidelines 2.0. No source edits, staging, commits or external actions by this reviewer.

## Reproduced checks

Independently authored [oracle.rs](artifacts/oracle.rs) before reading CC's implementation diff. Its fixed-array arithmetic computes group closure/order, complete S4/S3 membership, pairing images and both cosets without production `compose`, `induced` or example code. Production APIs construct the checked action and supply the query being tested. It is a no-argument public Rust client with only the provider dependency.

Executed against the unpacked candidate on **stable 1.101.0 and Rust 1.91.0, debug and release**, using separate manifests and targets under `/private/tmp/dm05a2.5JK0TUEJ/sol`, offline cached dependencies. All four runs passed:

- S4 pairings, in each of two generator orders: 24 acting elements, image six, kernel four, nine exact ordered queries, 72 retained witnesses and 48 wrong-side counterexamples per order. Every pair has eight results. All borrowed pointers refer to the action's own group; first-witness and diagonal parity hold.
- Faithful S3 natural action: nine queries, 18 witnesses, stabiliser order two and 12 wrong-side counterexamples. Its non-normal stabiliser distinguishes the product sides.
- C2 with two isolated fixed points: 16 queries, eight witnesses; unreachable pairs are empty and preserve `witness(None)`.
- Identity-only singleton and nontrivial group on an empty carrier pass. Invalid source, invalid target, both invalid, extreme indices, source-first errors and eager rejection before iterator consumption pass with unchanged witness errors.

Independently executed **all 29 packaged README examples on both compilers with warning-denied rustdoc**, including the eight explicit slot relabellings and disconnected example. The README bytes in the two packages match. The retained oracle is byte-identical to the executed file.

Reproduction convention: copy `artifacts/oracle.rs` to an external client's `src/bin/oracle.rs`, depend on the unpacked crate and run `cargo run --locked --bin oracle`, then add `--release`. The [artifact instructions and coordinator evidence](artifacts/README.md) retain the complete matrix and catalogue replay.

## Six-row decision

| Row | Decision and evidence |
|---|---|
| S1 | **done, reproduced** · Exact independently computed ordered lists, reference identity, repeated induced images, reversed generators, singleton and first witness. |
| S2 | **done, reproduced** · Eager typed errors, source-first ordering, disconnected/fixed/zero-point controls and witness parity. |
| S3 | **done, reproduced** · Both cosets for every S4 witness in both generator orders; faithful S3 control; explicit wrong-side inequalities. |
| S4 | **done, reconciled** · Inspected CC's full arithmetic fixture and coordinator's independent external catalogue replay on both packages/profiles: 51,984 exact ordered lists; sizes 0/1/2/4 occur 47,592/3,456/864/72 times; 5,472 witnesses, 14 orbits, T0/I9 opening and reversal. Coordinator executed this separate population; the small-action oracle does not claim catalogue coverage. |
| S5 | **done, reproduced/reconciled** · Source inspection proves immediate validation, allocation-free aligned scan and short-circuiting witness with no changed dependency/storage/other API. Documentation states order, multiplicity, borrowing and costs. All 29 README examples independently pass on both compilers; coordinator reproduced 33 crate doctests. |
| S6 | **done, reconciled** · Own four package-oracle runs and both README runs pass. Inspected coordinator's exact-pin stable/MSRV full matrices, formatting, warning-denied lint/docs, debug/release suites, archive provenance, packaged legacy lift checks and external client replays. These checks are independent of Luna. Coordinator separately owns the full matrix/downstream runs. |

No unresolved findings, deferrals, no-ops or additional iteration. This accepts the slice implementation at the named pin; it does not supply the separate fresh-context arc gate or authority to publish.

## Bubble-up to the arc

The only slice delivers its complete checked transporter query within the original three-file scope. The aligned borrowing scan preserves acting elements, prior first-witness clients and the finite-action boundary. Six opening rows are accounted for, the issued prompt remains intact, and the coordinator's reconciled close report describes the delivered scope honestly. Durable supporting evidence belongs in `artifacts/`; this report and the retrospective remain slice-root records when integrated. No structural arc-plan change or additional slice is needed. Registered comparisons/search remain Arc03 work.
