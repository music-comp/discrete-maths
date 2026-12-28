# D3 · Provisional CC evidence

Baseline a9aa43126ba695fe7c2289e331c64f2a5840ec24. Candidate in d.patch. No canonical edits or commits.

| Row | Proposed result | Evidence |
|---|---|---|
| S1 | proposed pass | tests/periodic.rs construction_is_strict, including singleton, finite positive anchor, period and ordered ratio validation. |
| S2 | proposed pass | registration_and_seams checks signed Euclidean decomposition, 76 → 75 and 180 → 200. degree_count supplies table size. |
| S3 | proposed pass | independent_unequal_enumeration, exact_internal_and_seam_ties, equal_grid_continuity_and_limits, nearly_unity_period_retains_large_indices. Virtual neighbors prevent endpoint clamping. Exact represented products decide ties. |
| S4 | proposed pass | Explicit equal tables compared with D2 away from ties, D1 and D2 retained in full suites. Project03 6c1e5e8 PeriodicScale ranks integer members using Euclidean division and reconstructs in i128. DM-09 no-op: different integer coordinate and origin-alignment semantics; only the Euclidean principle is shared. |
| S5 | proposed pending independent acceptance | stable 1.101.0 and 1.91.0 fmt check, locked all-target all-feature Clippy with warnings denied, warning-denied docs, locked all-feature debug/release tests including 29 doctests, package list and package verification passed. Coordinator and Sol must verify clean candidate, external clients and archive identity. |

API PeriodicGrid::new(anchor, period, ratios), degree_count(), value(index), nearest(target); PeriodicNearest exposes index, degree, period_index, value and log2_error. Ratios are owned. Signed index decomposition uses i64. Binary search includes virtual indices beyond i32 limits. Powers use a normal direct powf where possible, with a scaled logarithmic fallback for rescued extreme powers. Collapsed or inverted adjacent represented levels are rejected.

Failed trials included a malformed patch application (no source change), and an initial cargo package without --allow-dirty, rejected because the candidate is uncommitted. Repeated squaring in the initial draft accumulated error for periods near one at billion-scale indices. Direct powf plus scaled fallback corrected the coordinator's witness. Floating-point power and multiplication can still round. Extreme unrepresentable decisions return an error.

## Coordinator decision · 28 December 2026

All five rows accepted on `7b48ba9fde71018741b0deab995296160a6f10f1`, tree `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82`, parent `a9aa43126ba695fe7c2289e331c64f2a5840ec24`. [Independent reproduction](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Evidence and replay](artifacts/README.md)

The coordinator independently checked 18,420 searches and 3,381 midpoint decisions on each extracted provider, including the previously failing compressed-period endpoint. The [technical note](artifacts/README.md) records the draft correction and DM-09 comparison. `PeriodicGrid::decompose` at `src/logarithmic.rs:462` and the virtual-neighbour search at line 522 reuse standard Euclidean arithmetic. No new abstraction shared with the separate transport branch is justified. The existing Project05 owner retains TL14.

The staged package reached 211 test executions in 31 suites on each compiler. Stable line coverage measured 93.74% overall and 94.21% in the logarithmic module. A fresh detached clone reproduced the exact stable archive. Its SHA-256 is `d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff`. The 1.91.0 archive is `a1cc293215f3363eedc996f7e943a5ddfe74a4a2ec6f4763afa3f605c3d91a69` and extracts to the same tree. M3 must select the stable extraction on both compilers. The later consumer and paired checkpoint gates remain open.
