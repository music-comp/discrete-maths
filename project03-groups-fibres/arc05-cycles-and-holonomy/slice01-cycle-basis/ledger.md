# Slice01 · Integral graph cycles

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Spanning forest | Validate chosen root, parent order, deterministic orientation, connected and disconnected examples, empty and isolated vertices. Use petgraph. | correctness-grade | Arc05 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S2 | Based generators | Check root, shared stems, chord sign and ordering, walks versus compressed vectors, all unit non-tree coordinates. | correctness-grade | Arc05 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S3 | Integral counts | Test zero walks, backtracking, repeated and reversed walks, boundary sign, invalid paths, lengths and noncirculations. | correctness-grade | Arc05 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S4 | Reconstruction | Recover signed combinations with independent edge arithmetic. Exercise both i64 extremes, cancellation and output overflow. | correctness-grade | Arc05 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S5 | Scale and compatibility | Avoid recursion and dense cycle storage, check a deep graph and preserve earlier public behavior. | correctness-grade | Arc05 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
| S6 | Distribution | Run compiler gates, docs and shipped tests, archive and examples on both compilers and packaged catalogue GF07. | correctness-grade | Arc05 Slice01 | done | [Independent evidence](cdc-verification.md) · [Composition](closing-report.md) | |
