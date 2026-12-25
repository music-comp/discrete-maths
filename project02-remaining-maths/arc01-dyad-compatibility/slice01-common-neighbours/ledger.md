# Slice01 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| DS01 | Deterministic common neighbours | Test invalid indices, empty, isolated, identical, reversed, duplicate-edge, cyclic, triangle and multi-result inputs with ascending unique answers. | correctness-grade | Graph public API | done | [Walk](closing-report.md) · [Reproduced](cdc-verification.md) | |
| DS02 | Provider reuse | Inspect CSR implementation and compare against an independent finite adjacency oracle for all ordered endpoints of every simple graph through five vertices. | correctness-grade | petgraph policy | done | [Walk](closing-report.md) · [Reproduced](cdc-verification.md) | |
| DS03 | Provider delivery | Verify README usage, warning-free rustdoc, locked tests, format, lint, release integrations and packaged contents. | correctness-grade | Delivery | done | [Walk](closing-report.md) · [Reproduced](cdc-verification.md) | |
