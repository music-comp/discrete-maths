# Slice01 · Compare, change coordinates and search

[Ledger](ledger.md) · [Arc](../arc-plan.md) · [Initial assignment](cc-prompt.md)

Project11 needs actual registered arrivals and shortest paths. Starting from the checked integer step, compare walks with common endpoints and express motion in different coordinates. Expose a bounded integer search using the same step and the existing finite BFS engine. Keep the public finite search, rank order and first-discovery rules. Ship a small example where the same finite state has two registered meanings. The [coordinator’s evidence](artifacts/README.md) will include the full eight-rank catalogue outside the crate. Changing tuning policy or composing the consumer’s quartet is outside scope.

## Readiness

Inspected the clean `a17134e` source. Connection::compare and reframe in src/transport.rs establish endpoint and frame conventions. src/transport/integer.rs owns the borrowed finite connection, inverse validation, prefix walk and selected step. src/transport/search.rs owns the petgraph view and error order. Option alone cannot distinguish arithmetic failure from a blocked direction. Tests in tests/integer_lifts.rs and tests/search.rs and the packaged example define preservation targets. Rust guides 02–04 and 13 favour explicit borrowing, typed errors, safe widened arithmetic and compiled examples. The [recipe](cc-prompt.md#recipe) and six rows specify behaviour, including the negative controls from both prior retrospectives. No held design decision. Local integration by the coordinator, independent CDC review of Luna’s implementation and fresh composition review are required before closure.

**Accepted locally · 28 December 2026** at `5b3152b`. [Return](closing-report.md) · [Independent decision](cdc-verification.md) · [Retrospective](cdc-retrospective.md). The initial assignment was the only issued prompt.
