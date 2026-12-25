# Slice01 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| DS01 | Induced graph preserves identity | Every subset of every simple graph through order five. Check edges, parent and local maps, isolates, empty input, duplicates, shuffled order, bad vertices, untouched parent and mapped shortest routes. | correctness-grade | DP02 | done | [Walk](closing-report.md) · [Review](cdc-verification.md) | |
| DS02 | Only unavoidable internal vertices | Compare every ordered pair through order five with independent deletion reachability. Cover reverse, identity, disconnected, off-path articulation, longer bypass and invalid endpoints. | correctness-grade | DP02 | done | [Walk](closing-report.md) · [Review](cdc-verification.md) | |
| DS03 | Compose petgraph | Inspect storage, filtering, traversal and connectivity. No new graph engine or enumeration of all paths to find cuts. Document complexity and choices. | correctness-grade | Project policy | done | [Walk](closing-report.md) · [Review](cdc-verification.md) | |
| DS04 | Public surface and adoption | Run public README example and Rust docs, lint, test both profiles, package, inspect pin, verify extracted client and 30 held views in mt. | correctness-grade | Integration | done | [Walk](closing-report.md) · [Review](cdc-verification.md) | |
