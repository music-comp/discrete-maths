# Project01 · Arc06 · Slice01 · Evidence ledger

[Plan](slice-plan.md) · Track proposed evidence and independent reproduction separately.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | Physical L1 and assignment | Absolute differences, sorted assignment, source order, negatives, ties and mismatch. Compare permutation minima. | serious | Arc06 | done | [Integration](closing-report.md) · [Independent review](cdc-verification.md) | Permutation oracle and original positions. |
| S02 | Finite costs and errors | Check u64::MAX, i64 extremes, checked sum, zero and invalid sizes. Earlier overflow precedes later emptiness. | serious | Arc06 | done | [Integration](closing-report.md) · [Independent review](cdc-verification.md) | Checked endpoints and precedence. |
| S03 | Complete ordered top-K paths | Reverse-index ties, missing edges and layers, duplicates, reconstruction, bounded histories, losing-prefix overflow and independent Cartesian products. | serious | Arc06 | done | [Integration](closing-report.md) · [Independent review](cdc-verification.md) | Cartesian order, multiplicity and long ties. |
| S04 | Backend, public boundary and provenance | Petgraph incoming incidences, no complete path expansion, clear bounds, docs and original credit. | serious | Arc06 | done | [Integration](closing-report.md) · [Independent review](cdc-verification.md) | Weighted petgraph incidences and bounded reconstruction. |
| S05 | Standalone package and clients | Stable and 1.91.0 locked lint, tests, docs, release, verified archives and nonmusical external example. | serious | Arc06 | done | [Integration](closing-report.md) · [Independent review](cdc-verification.md) | Both toolchains and extracted clients. |
