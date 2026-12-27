# Slice01 · Exact ratios and multiples

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Bounded lazy multiples | Test 110 through 16, singleton, fractional base, first invalid argument, nonfinite and nonpositive base, nonfinite last product, extreme indices and constant-space access. | correctness-grade | Arc01 D1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S2 | Exact ratios | Check constructor validity, canonical form, ordering against integer comparisons, reduced terms 1 through 4096 and period boundaries including powers of two. | correctness-grade | Arc01 D1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S3 | General periods | Verify coprimality, independent exact reconstruction, signed carry, 3/4 with period two, 10 with period three, non-integral periods and sub-unit inputs. | correctness-grade | Arc01 D1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S4 | Numerical boundaries | Exercise cancellable large operands, malformed components, period at or below one, near-one period and unrepresentable result. Verify termination and errors in both profiles. | correctness-grade | Arc01 D1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
| S5 | Usable package | Review dependencies, run both complete compiler matrices and exercise rustdoc and README examples against the unpacked package. Confirm no music policies or unexpected edits. | correctness-grade | Arc01 D1 | done | [Independent reproduction](cdc-verification.md) · [Report](closing-report.md) | |
