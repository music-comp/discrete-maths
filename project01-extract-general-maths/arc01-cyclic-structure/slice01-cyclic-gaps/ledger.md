# Slice 01 · Acceptance ledger

[Slice contract](slice-plan.md) · [Assignment draft](cc-prompt.md). CC records the candidate and attestation. CDC independently reproduces each criterion before acceptance. Keep each row open until a justified disposition. The [project evidence rules](../../ledger.md) apply. Use the literal input table in the slice plan for all named cases.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | The dedicated source candidate has exactly the agreed scope | Inspect status, name-status diff against 9953e60, explicit file list, toolchain and both repository identities. Check that no source in mt-rs changed as part of this slice. | serious | Baseline and scope | open |  |  |
| S02 | The approved package name and its import path work with no dependencies | Inspect Cargo metadata, normal dependency tree, crate exports and external integration test imports. Require edition 2024 and rust-version 1.91.0. | correctness-grade | Public contract | open |  |  |
| S03 | Positive directed gaps include a full turn for equal endpoints | Run named pair, order, period-one, equality and wrap tests in tests/cyclic.rs. Inspect the shared forward calculation. | correctness-grade | Semantics 2 | open |  |  |
| S04 | Sorted partitions close at the right cut | Test periods 12 and 16, singleton and nonzero initial point. Compare exact arrays including the final gap. | correctness-grade | Semantics 3 | open |  |  |
| S05 | Reconstruction preserves start and orientation | Assert the non-minimum-start rhythm, singleton and canonical return without an extra endpoint. | correctness-grade | Semantics 4 | open |  |  |
| S06 | Invalid inputs receive deterministic typed errors | Exercise all error variants and competing failures listed in the table. Check positions, values and input reuse. | serious | Semantics 1–5 | open |  |  |
| S07 | Arithmetic remains correct at bounds | Run maximum-word seam and excessive-total checks in debug and release. Inspect intermediate types, subtraction order, complexity and absence of partial writes. | correctness-grade | Semantics 4–5 | open |  |  |
| S08 | Independent finite checks constrain both directions | Confirm 127 nonempty subsets and 448 cut comparisons against a step counter on the seven-pulse circle. Inspect the comparison algorithm. | correctness-grade | Discriminating tests | open |  |  |
| S09 | The public route is teachable | Inspect README title, both worked examples, rustdoc errors, public error fields and runnable doctests. Require the stack versus sorted-set distinction. | correctness-grade | Engineering choices | open |  |  |
| S10 | The original lineage travels with the package | Compare the distributed notice and licence with 20c9f2a, f56c915 and 9953e60. Verify credited contributors, paths, transfer method and revision links. | serious | Baseline and scope | open |  |  |
| S11 | The complete slice command set passes on the named source | Rerun the commands under Engineering choices and proof with the committed candidate. Confirm actual stable and 1.91.0 results including clean packaging. | serious | Engineering choices | open |  |  |
| S12 | An outside client runs from the extracted archive | Inspect package manifest and files, dependency path and checksum. Execute the external rhythm, gap and failure assertions from scratch outside both source trees. | serious | Engineering choices | open |  |  |
| S13 | The return names the real handoff and outstanding obligations | Check intake coverage, source-cited contract, actual revisions, original/remaining scope, receipts and adoption owner in closing-report.md. Inspect independent CDC verification at close. | serious | Exit and assignment history | open |  |  |
