# Explicit periodic grids

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Construction | Validate finite positive anchor, P > 1 and 1 = r₀ < … < rₘ₋₁ < P. Reject empty, duplicate, unordered, nonfinite and out-of-period entries. Include singleton. | correctness-grade | DA01–10, DM-09 | done | [Report](closing-report.md) · [Independent review](cdc-verification.md) | Reproduced |
| S2 | Registration | Return degree, signed period, checked flattened index, realised value and signed log₂ residual. Round-trip neighbours around zero and across negative periods, including 76 → 75 and 180 → 200. | correctness-grade | DA01–10, DM-09 | done | [Report](closing-report.md) · [Independent review](cdc-verification.md) | Reproduced |
| S3 | Decisions | Independently enumerate unequal collections and test exact geometric ties and immediate neighbours at internal and period seams. Check finite extremes, unrepresentable and collapsed levels. | correctness-grade | DA01–10, DM-09 | done | [Report](closing-report.md) · [Independent review](cdc-verification.md) | Reproduced |
| S4 | Continuity | Cross-check explicit equal grids against D2 away from ties, exercise D1–D2 and compare the registration semantics with Project03 for DM-09. | correctness-grade | DA01–10, DM-09 | done | [Report](closing-report.md) · [Independent review](cdc-verification.md) | Reproduced |
| S5 | Distribution | Rust 1.91.0 and stable. Check README, public clients, locked debug/release, lint, docs, package contents, provenance and single stable archive handoff. | correctness-grade | DA01–10, DM-09 | done | [Report](closing-report.md) · [Independent review](cdc-verification.md) | Reproduced |
