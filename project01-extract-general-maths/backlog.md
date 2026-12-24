# discrete-maths · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md)

## 1. Full fixes pass across both libraries

**Open · first priority as soon as the extraction and migration are integrated after Arc06.** Duncan requested this on 24 December 2026. Start from the exact paired revisions, before new feature work. Internet publication is not a prerequisite. A defect blocking an active slice still belongs in that slice.

Sophie coordinates both repositories. CDC reconciles each finding with its source, scopes the fixes and independently checks the result. CC reproduces and repairs defects. Bring changes to public musical semantics, scope or release decisions to Duncan.

- [ ] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [ ] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [ ] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [ ] Recheck both compilers, all feature combinations, supported platforms, documentation, archive identity, downstream installation, CLI and musical behaviour. Compare against 0.7.3 and the immediate pre-fix pair, including path order, dyads, all Four Returns rows and MIDI bytes. Record final counts and exact revisions in both backlogs.

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### DM-01 · Reconcile every mathematical operation

**Open · Arc06 and full pass.** Finish the current and inherited inventory in [P06–P16](ledger.md). Revisit retained arithmetic and check for duplicate or stranded algorithms, incorrect boundary handling, missing provenance and gaps in published documentation. Confirm each graph operation uses petgraph wherever it can, including compositions. Check [the graph inventory](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#ownership-and-historical-coverage) against the final pair.

### DM-02 · Make the paired package checks reproducible

**Open · tooling.** Concurrent clients saw an existing .cargo-ok file while unpacking thiserror 2.0.24. [A fresh offline run passed](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks). Check separate caches or serial preparation and run both compilers from cold and warm caches. Confirm the selected 1.91.0 toolchain includes the required components. Record whether the race can be reproduced and how the chosen setup prevents it.

### DM-03 · Verify coverage accounting

**Open · verification.** The two integrated runs hit 8,458 lines but counted 243 versus 244 executable lines in graph.rs. Compare tool versions, feature selection and per-file reports at identical commits. Record the explanation or reproducible difference separately from [standalone coverage](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks). Both runs exceeded the threshold.

### DM-04 · Provider release dependency

**Waiting for release decision.** Verify the approved provider archive, version, notices, checksums and external clients. The normal mt-rs build needs the released provider on crates.io. Coordinate with [MT-03](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md). Publication needs separate authorisation.
