# Project01 · Arc06 · Slice01 · Optimisation provider

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Issued assignment](cc-prompt.md)

CDC designed this slice and Sophie approved the first handoff. The provider is `8e6cd5266a6b7bc0298403eef1754bc609b44ad7` in /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x. Musical witnesses are at `24226d8cda266404ed5bc38cf1ba947bc31a769c` in /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.8.x. Deliver a standalone module usable for machine positions and route choices. No consumer edits here.

## Contracts

Expose src/optimisation.rs from src/lib.rs. Provide positional_l1 and rank_assignment on two borrowed i64 slices. Return Result with u64 distance or an owned RankAssignment respectively. Give access to the target indices in original source order and total cost. Mismatched lengths are typed with both lengths. Use abs_diff, including the entire signed range. Sort (coordinate, original index) pairs, match equal ranks and write the permutation in source order. The uncrossing inequality proves optimality. Distinguish positional distance from the minimum. Provide add_cost(u64, u64) returning Result with CostOverflow. Use named error types, including indexed layered overflow, and getters on immutable result records.

top_k_layered_paths takes layer widths as &[usize], k as usize, and impl FnMut(layer, from, to) -> Option<u64>. Layer is the zero-based destination layer. Return Result<Vec<LayeredPath>, LayeredPathError>. Expose indices, edge costs and total cost. None means no edge. Zero K and no layers yield no paths. A single layer gives zero-cost singletons. Empty or unreachable layers end reachability. Check layers in sequence, including every expansion of retained prefixes before truncation. Do not scan ahead and suppress an earlier overflow. A maximal finite cost is valid. Ties are lexicographic on reversed candidate indices, preserving multiplicity.

Use a weighted incoming petgraph star per destination or equivalent bounded petgraph composition. Avoid retaining a quadratic graph or all possible routes. Traverse sources and their ranked prefixes in ascending order. A bounded max-heap keyed by cost, predecessor index and predecessor rank retains K states. Final ranking uses cost, destination and rank. Reconstruct using stored backpointers and weights. Do not reserve unrestricted K. Document bounds and callback behaviour.

## Assignment history

- v1.0 · 2026-12-24. CDC design accepted, initial provider work issued by Sophie. Independent acceptance required before consumer migration.

- v1.1 · 2026-12-24. Closed locally after [independent verification](cdc-verification.md).
