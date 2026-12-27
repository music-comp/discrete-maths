# Slice01 · Finite projections and torsors

Give a caller the preimage of each base point, validate a choice of representative, then ask which group element connects two states of the same fibre. Preserve global state identity and the distinction between unoccupied and unknown base points. The action uses local indices in declared fibre order. No music-specific types, dependencies, graph operations or changes to earlier APIs.

[Ledger](ledger.md) · [Arc](../arc-plan.md). The [assignment](cc-prompt.md) names delivery paths, failure cases, independent oracles and package gates. Exit requires reviewed integration on release/0.2.x and evidence on both toolchains. Durable checks belong here in `artifacts/`. The final gate composes the package with mt-rs outside the library.

## Assignment history

- 27 December 2026 · Initial prompt. Author checked e1fee0f group.rs, lib.rs, tests/groups.rs, traversal/transposition.rs, README and CI. The action already checks products but its witness need not be unique. The recipe validates regularity before reusing witnesses. Apply rust-guidelines API-39 and API-23 to checked domains and typed errors, API-02 to borrowing the action, API-20 to runnable rustdoc. No held decisions.

- 27 December 2026 · [Correction 01](cc-prompt-iteration01.md) follows two Rust 1.91 Clippy failures at b4723c3. S6 remains open for a fresh run.
