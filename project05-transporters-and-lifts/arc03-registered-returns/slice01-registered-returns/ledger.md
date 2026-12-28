# Slice01 · Registered returns

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Comparison acts at the destination | Recover both ways, include empty paths, noncommuting example, wrong order, endpoints and overflow. | correctness-grade | TL08 | done | [Independent review](cdc-verification.md) | Noncommuting literal maps and reversed comparison. |
| S2 | Coordinates change without altering playback | Check ranks and representative changes independently and together, reindex at source, reconstruct all intermediate states, invalid shapes, empty and isolated fibres, both overflow signs and cancellation. | correctness-grade | TL09 | done | [Independent review](cdc-verification.md) | Reconstructed physical traces, bad shapes and i64 extremes. |
| S3 | Loop returns respect rank | Check conjugation, rank-fixing cancellation versus a counterexample, finite disagreement with register and zero versus four laps. | correctness-grade | TL09–11 | done | [Independent review](cdc-verification.md) | Rank-sensitive cancellation and [Four Returns](artifacts/registered.rs). |
| S4 | Search uses actual coordinates | Compare complete states against independent small-domain distances, including repeated IDs with different coordinates, bounds, ties and blocked edges. Retain the existing petgraph traversal. | correctness-grade | TL12 | done | [Independent review](cdc-verification.md) | [Independent reference](artifacts/oracle.rs) compares 4,950 shortest-distance queries. |
| S5 | Failures have distinct meanings | Check endpoint and budget order, limit versus unreachable, selected-edge overflow, unrelated rank overflow, early exit and no partial success. | correctness-grade | TL12 | done | [Independent review](cdc-verification.md) | Explicit typed errors, ordering and early stops. |
| S6 | Checked public package is usable | Runnable four-rank and search examples, prior API and package inputs, both toolchain matrices, docs, archived examples and consumers. | serious | TL13, TL15 | done | [Independent review](cdc-verification.md) | [Both compilers and distributions](artifacts/README.md) including the corrected MSRV fixture. |

[Closing report](closing-report.md) · [Retrospective](cdc-retrospective.md) · Source `5b3152b6b2e8106d32ba92b1be94a692fd15cd41`.
