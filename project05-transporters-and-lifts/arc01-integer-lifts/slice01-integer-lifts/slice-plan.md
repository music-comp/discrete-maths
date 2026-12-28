# Slice01 · Checked integer lifts

[Ledger](ledger.md) · [Arc plan](../arc-plan.md) · [Assignment](cc-prompt.md)

Carry one integer in addition to the rank in a validated finite connection. Use checked i64 arithmetic throughout. Map operations use local ranks. Traces take and return global state IDs with integer coordinates. For e then f add e’s shift to f’s shift at the arrival rank. Reverse by negating at the permuted rank. Empty paths have zero displacement and preserve the starting state.

Keep a walk map’s checked prefix coefficients separate from a single trace’s intermediate coordinates. A representable net shift can hide an overflowing trace. Invalid input or arithmetic must yield an error without partial results. Test both cases on every supported compiler.

CC owns the source, integration tests, a runnable README triangle, rustdoc and the CI release list. CDC independently checks the actual packaged API against literal oracles. The coordinator reproduces both distributions and the musical example. Use Rust for all helpers. Keep supporting records in [artifacts](artifacts/README.md). Leave later operations to their named arcs.

**Accepted locally, 28 December 2026.** [Return and reconciliation](closing-report.md) · [Independent decision](cdc-verification.md) · [Retrospective](cdc-retrospective.md). The assignment above is the sole issued prompt.
