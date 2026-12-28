# Arc02 · Provider composition

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | Provider capability | Independently test the complete D2 contract from the packaged crate. Reconcile child changes with DA03–05 including numerical limits. | correctness-grade | DA03–05, DA07–09 | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
| A2 | Exact decisions | Check ties on both sides and residuals with a separate oracle. Include scaling, endpoints, non-octave periods and signed coordinates. | correctness-grade | DA03–05, DA07–09 | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
| A3 | Handoff | Verify both consumer compiler runs resolve the same D2 extraction. Compare actual command output with independent numbers and the library. | correctness-grade | DA03–05, DA07–09 | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
| A4 | Compatibility | Replay D1, earlier APIs, both compiler suites, docs, examples and package contents. Record scope and carry forward checkpoint evidence. | correctness-grade | DA03–05, DA07–09 | done | [Report](closing-report.md) · [Independent reproduction](cdc-verification.md) | |
