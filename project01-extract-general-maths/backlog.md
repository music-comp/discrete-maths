# discrete-maths · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md)

## 1. Full fixes pass across both libraries

**Local pass complete · 24 December 2026.** [Arc07](arc07-full-fixes-pass/closing-report.md) · [Detailed checks and fixes](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Independent review](arc07-full-fixes-pass/cdc-verification.md). The reviewed release commits are discrete-maths 2f32bf25ec4bca03190626ffd6351d9b56ad703f and mt-rs e0481968d9b093d381e169a0305c89e002a05259. The six extraction arcs remain intact.

[Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/51672662338) and [adopter CI](https://github.com/music-comp/mt-rs/actions/runs/51672666763) passed at 62ab685055a23771f5e443b04b2fdffa5b18e513 and 201904aa3839ca167e4ec9439985611cf7d9b29a before remediation. Neither planning branch has a push workflow. Post-fix hosted checks remain open under DM-06.

Both Rust versions passed all six configurations locally, including 1,114 all-feature workspace results each. Four cold and warm package runs passed. All 55 programs ran on each compiler. The comparison covered 162,663 observation rows, 104 CLI lines, 64 dyad lines, 7,018 graph CLI lines, 2,101,092 ordered paths, 10,668,000 ascending MIDI quartets, 49 Four Returns rows and byte-identical MIDI. See the detailed checks for per-test baselines and artifact digests.

- [x] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [x] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [x] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [ ] Complete hosted platform checks on the new pair (DM-06) and ordinary unpatched installation (DM-04 and MT-03). Local source, staged delivery and musical comparisons passed.

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### DM-01 · Reconcile every mathematical operation

**Reconciled locally. The operation register joins all six families to their owners. The remaining CLI conversion now delegates to Pitch. No additional provider Rust repair was required.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

[Arc06 evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md#ownership-and-historical-coverage) covers 65 historical and 161 current Rust paths plus the assignment and optimisation callers. Reconcile the current and inherited operation inventories under [P07–P16](ledger.md). Revisit retained arithmetic and check for duplicate or stranded algorithms, incorrect boundary handling, missing provenance and gaps in published documentation. Confirm each graph operation uses petgraph wherever it can, including compositions. Check [the graph inventory](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#ownership-and-historical-coverage) against the final pair.

### DM-02 · Make the paired package checks reproducible

**Repaired and retested. Each stage owns its cache. No recurrence of the shared unpack failure. The separate source override collision has a locked release-client regression.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

Arc06 passed with offline staging on both compilers. This does not explain the earlier concurrent unpack failure. Concurrent clients saw an existing .cargo-ok file while unpacking thiserror 2.0.24. [A fresh offline run passed](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks). Check separate caches or serial preparation and run both compilers from cold and warm caches. Confirm the selected 1.91.0 toolchain includes the required components. Record whether the race can be reproduced and how the chosen setup prevents it.

### DM-03 · Verify coverage accounting

**Explained. The linked incremental test loses an unexecuted filter region. The provider archive retains it. Both settings covered 8,587 lines.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

Both Arc05 profiles covered 8,458 lines. Both Arc06 profiles covered 8,569 lines, out of 8,911 and 8,912 respectively. I re-exported all four original profiles. In each pair only one includes the unexecuted Graph::edges predicate on graph.rs line 147. That accounts for the 243 versus 244 graph lines. [Arc05 evidence](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks) · [Arc06 evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md#coverage-accounting).

Repeat with matching compiler, target, feature set, test binaries and coverage tools. Compare the JSON segments at columns 37, 38, 41 and 42. Record why the closure appears in only one report and check the separate dependency warnings using llvm-cov export --dump. Preserve both original results.

### DM-04 · Provider release dependency

**Waiting for release decision.** Verify the approved provider archive, version, notices, checksums and external clients. The normal mt-rs build needs the released provider on crates.io. Coordinate with [MT-03](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md). Publication needs separate authorisation.


### DM-05 · Historical rhythm calculations

**Awaiting scope decision from Duncan.** [Timing evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/artifacts/files.md#timing-disposition). Two retired operations have no current callers. Decide whether to commission checked duration ratios and conversion from ticks to elapsed time, including rounding, invalid tempo and overflow. This is a possible extension, separate from repairs to current behaviour.

### DM-06 · Verify the corrected workflow on GitHub

**Open until the corrected commits run on GitHub.** Checkout v6 replaces the deprecated runtime at 2f32bf2 and 98aeec4. The adopter pins that provider in its nested checkout and updates the main-only Codecov action. Local workflow and dependency checks passed. When authorised, push the provider first, confirm its exact SHA and then run the consumer against it. Verify every platform job. The main-only upload remains outside release-branch CI.
