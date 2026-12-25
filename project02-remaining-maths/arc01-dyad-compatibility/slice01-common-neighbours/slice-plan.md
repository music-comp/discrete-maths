# Slice01 · Common neighbours in indexed graphs

[Assignment](cc-prompt.md) · [Ledger](ledger.md) · [Arc](../arc-plan.md)

Expose Graph::common_neighbors with stable behaviour on the petgraph CSR. Demonstrate reuse with both a generic graph and the actual OTH catalogue. The first consumer is a composer comparing C–G with E–B. Preserve all seven possible connectors. Existing parents and ranked lineages remain available. The source baselines, test environment and limits are in the arc plan. Active assignment cc-prompt.md. This is the only slice in this arc.

## Exit and readiness

The ledger defines the observable checks. The actual Graph borrows sorted CSR neighbour slices, while the old dyad lookup owns sorted rows of symbols. The prompt uses the former for adjacency and retains edge labels separately. Tests distinguish adjacency from union, overlap and shortest paths, and distinguish musical order from vertex order. Rust API design, type design and documentation guides support private validated values and fallible constructors. Parent rows and CLI keep existing spelling rules. The provider pin change is required in all three current locations. No new dependency or publication. CC may choose private layout within the public contract.

CC returns a proposed close with intake and evidence. Root records it under the owning slice, with durable supporting material in artifacts/. Sol must review the actual result and reproduce the checks. A passing candidate still needs release-branch integration, composition, parent reconciliation and a retrospective. Source checks and package checks have distinct evidence.
