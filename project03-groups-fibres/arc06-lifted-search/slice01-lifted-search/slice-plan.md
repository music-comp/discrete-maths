# Slice01 · Find a shortest lifted walk

[Plan](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

Use the connection to generate the actual neighbours of each state. Search with unit edge cost, a deterministic tie rule and an explicit distinct-state budget. Preserve an optional caller-defined register as part of the key. A finite state can recur at a higher octave. A directional constraint can reject a reverse move even when the transport has an inverse.

The [survey](../../../artifacts/05-rust-library-survey.md) favours petgraph. Its BFS over a lifted adjacency view supplies the traversal. Base graph distance alone identifies the two ends of a swap loop. An undirected edge filter would also admit the forbidden descent. Keep only the state mapping, policy, resource checks and path recovery that the traversal needs. No eagerly materialised Cartesian product. Compare with independently enumerated paths before packaging the composition.

## Assignment history

- 27 December 2026 · The coordinator and Sol agreed to distinguish endpoint errors, range-filtered transitions and exhausted discovery budgets. Preserve complete registered keys as recommended by Arc05.
