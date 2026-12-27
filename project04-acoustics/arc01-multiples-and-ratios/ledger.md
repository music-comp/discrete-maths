# Arc01 · Provider composition

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | Reviewed source | Reconcile S1–S5, the integration tree, API changes and dependency rationale with D1. Check both compiler suites and distribution. | correctness-grade | DA01–02, DA07–09 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| A2 | Exact arithmetic | Independently reconstruct integer ratios and bounded rational inputs including negative carry. Compare specialisation and general reduction. Exercise cancellation and overflow. | correctness-grade | DA01–02, DA07–09 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| A3 | Real handoff | Test the packaged D1 public API from an external client and verify the same archive digest, resolved provider and actual M1 series on the paired source pins. | correctness-grade | DA01–02, DA07–09 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| A4 | Continuity | Check earlier API and README examples on supported compilers, reconcile findings, scope and open checkpoint obligations. | correctness-grade | DA01–02, DA07–09 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
