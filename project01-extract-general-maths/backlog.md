# discrete-maths · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md)

## 1. Full fixes pass across both libraries

**Ready · first priority.** [Arc06](arc06-assignment-and-optimal-paths/closing-report.md) integrated locally on 24 December at discrete-maths `62ab685055a23771f5e443b04b2fdffa5b18e513` and mt-rs `201904aa3839ca167e4ec9439985611cf7d9b29a`. Run the complete pass against both, including fixes outside the six arcs. Duncan requested this on 24 December 2026. Start from the exact paired revisions, before new feature work. Internet publication is not a prerequisite. A defect blocking an active slice still belongs in that slice.

Sophie coordinates both repositories. CDC reconciles each finding with its source, scopes the fixes and independently checks the result. CC reproduces and repairs defects. Bring changes to public musical semantics, scope or release decisions to Duncan.

- [ ] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [ ] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [ ] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [ ] Recheck both compilers, all feature combinations, supported platforms, documentation, archive identity, downstream installation, CLI and musical behaviour. Compare against 0.7.3 and the immediate pre-fix pair, including path order, dyads, all Four Returns rows and MIDI bytes. Record final counts and exact revisions in both backlogs.

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### DM-01 · Reconcile every mathematical operation

**Open · full pass.** [Arc06 evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md#ownership-and-historical-coverage) covers 65 historical and 161 current Rust paths plus the assignment and optimisation callers. Reconcile the current and inherited operation inventories under [P07–P16](ledger.md). Revisit retained arithmetic and check for duplicate or stranded algorithms, incorrect boundary handling, missing provenance and gaps in published documentation. Confirm each graph operation uses petgraph wherever it can, including compositions. Check [the graph inventory](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#ownership-and-historical-coverage) against the final pair.

### DM-02 · Make the paired package checks reproducible

**Open · tooling.** Arc06 passed with offline staging on both compilers. This does not explain the earlier concurrent unpack failure. Concurrent clients saw an existing .cargo-ok file while unpacking thiserror 2.0.24. [A fresh offline run passed](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks). Check separate caches or serial preparation and run both compilers from cold and warm caches. Confirm the selected 1.91.0 toolchain includes the required components. Record whether the race can be reproduced and how the chosen setup prevents it.

### DM-03 · Verify coverage accounting

**Difference identified · reproducibility check open.** Both Arc05 profiles covered 8,458 lines. Both Arc06 profiles covered 8,569 lines, out of 8,911 and 8,912 respectively. I re-exported all four original profiles. In each pair only one includes the unexecuted Graph::edges predicate on graph.rs line 147. That accounts for the 243 versus 244 graph lines. [Arc05 evidence](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks) · [Arc06 evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md#coverage-accounting).

Repeat with matching compiler, target, feature set, test binaries and coverage tools. Compare the JSON segments at columns 37, 38, 41 and 42. Record why the closure appears in only one report and check the separate dependency warnings using llvm-cov export --dump. Preserve both original results.

### DM-04 · Provider release dependency

**Waiting for release decision.** Verify the approved provider archive, version, notices, checksums and external clients. The normal mt-rs build needs the released provider on crates.io. Coordinate with [MT-03](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md). Publication needs separate authorisation.


### DM-05 · Historical rhythm calculations

**Awaiting scope decision from Duncan.** [Timing evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/artifacts/files.md#timing-disposition). Two retired operations have no current callers. Decide whether to commission checked duration ratios and conversion from ticks to elapsed time, including rounding, invalid tempo and overflow. This is a possible extension, separate from repairs to current behaviour.
