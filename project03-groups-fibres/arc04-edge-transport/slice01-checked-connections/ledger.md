# Slice01 · Connections

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Complete edge maps | Check base count, coverage, duplicates, loops, nonedges, malformed permutations, degrees, unequal fibres and inconsistent reverses. | correctness-grade | Arc04 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S2 | Boundary cases | Test empty graph, empty fibres, isolates, disconnected components of distinct sizes, sparse and interleaved global IDs and invalid indices. | correctness-grade | Arc04 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S3 | Walk laws | Test zero steps, inverse, backtracking, repeats and explicit joins including mismatch. Use a noncommuting oracle. | correctness-grade | Arc04 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S4 | Lifting | Retain start and each intermediate global state. Check each projection, invalid starts and failures partway. | correctness-grade | Arc04 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S5 | Comparison | Check equal endpoints, order on target, failures on different endpoints and contrast with identity maps. Include a musical example. | correctness-grade | Arc04 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S6 | Distribution | Check formatting, Clippy, tests, release target, docs, packaging and actual README clients on both toolchains. | correctness-grade | Arc04 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
