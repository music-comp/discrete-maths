# Project01 Arc05 Slice01 · Petgraph graph provider

Status: issued v1.0 on 24 December 2026. Author: CDC /root/director5. No implementation or acceptance is claimed.

## Outcome and authority

Deliver a complete standalone backend-independent indexed undirected simple-graph module. It supplies every generic graph operation needed by mt-rs and its graph examples before any consumer migration. Provider input is clean release/0.1.x `e715c3c16e17875d72904c168fbb3c36b88381e6`; consumer remains at accepted `974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c`. Both live identities and clean states were read for this design. Governing Project01/Project08 Arc05 plans and ledgers remain authoritative. Sophie owns their amendments, first dispatch and every shared mutation/index/commit. CC implements only in its assigned private export. CDC independently reviews from Sophie-supplied actual pins. No further agent, remote action, version change, project acceptance or Arc06.

## Approved design contract

Add public `graph` module with `Graph` storing exactly one canonical adjacency representation: private `petgraph::csr::Csr<(), (), petgraph::Undirected, usize>`. Depend on petgraph 0.8.3, preferably `default-features = false, features = ["std"]`; confirm actual required feature compilation. Do not expose petgraph types or add petgraph to mt-rs. A transient directed shortest-path DAG and per-query distances/order/count vectors are derived analysis, not a second persistent adjacency store.

Approved public API

```rust
pub struct Graph { /* private CSR */ }
pub enum GraphError {
    VertexOutOfRange { vertex: usize, vertex_count: usize },
    SelfLoop { vertex: usize },
    PathCountOverflow { source: usize, vertex: usize },
}
pub struct DistanceCounts {
    pub distances: Vec<Option<usize>>,
    pub counts: Vec<u64>,
}
impl Graph {
    pub fn new(vertex_count: usize, edges: &[(usize, usize)]) -> Result<Self, GraphError>;
    pub fn from_predicate(vertex_count: usize, adjacent: impl FnMut(usize, usize) -> bool) -> Self;
    pub fn vertex_count(&self) -> usize;
    pub fn edge_count(&self) -> usize;
    pub fn degree(&self, vertex: usize) -> Option<usize>;
    pub fn degree_distribution(&self) -> std::collections::BTreeMap<usize, usize>;
    pub fn neighbors(&self, vertex: usize) -> Option<&[usize]>;
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + '_;
    pub fn arcs(&self) -> impl Iterator<Item = (usize, usize)> + '_;
    pub fn two_step_walks(&self, source: usize) -> Option<impl Iterator<Item = [usize; 3]> + '_>;
    pub fn is_connected(&self) -> bool;
    pub fn distances_from(&self, source: usize) -> Result<Vec<Option<usize>>, GraphError>;
    pub fn distance(&self, source: usize, target: usize) -> Result<Option<usize>, GraphError>;
    pub fn eccentricity(&self, source: usize) -> Result<usize, GraphError>;
    pub fn diameter(&self) -> usize;
    pub fn center(&self) -> Vec<usize>;
    pub fn shortest_paths(&self, source: usize, target: usize) -> Result<Vec<Vec<usize>>, GraphError>;
    pub fn distances_and_counts_from(&self, source: usize) -> Result<DistanceCounts, GraphError>;
    pub fn passing_points(&self, source: usize, target: usize) -> Result<Vec<usize>, GraphError>;
    pub fn betweenness_centrality(&self) -> Result<Vec<f64>, GraphError>;
}
```

Graph, GraphError and DistanceCounts implement meaningful Debug; Graph is Clone; GraphError implements Display and std::error::Error and supports exact matching in tests. No serde feature is required in the provider: mt-rs owns its historical wire shape. No public graph mutators are required.

Construction preserves all `vertex_count` positions including trailing isolates. Validate each supplied pair in input order: first endpoint bounds, second endpoint bounds, then self-loop; stop on first error and return no graph. Duplicate and reversed edges are idempotent. `from_predicate` calls the predicate once for each i<j in lexicographic pair order and delegates generic storage construction; the predicate defines domain membership, not backend policy. CSR rows are ascending borrowed `&[usize]`. `edges` is lexicographic unique i<j; `arcs` is lexicographic directed adjacency (both orientations). `two_step_walks(s)` orders mid then target ascending, includes returns to s, and preserves multiplicity through distinct mids. Invalid source yields None.

Distance queries validate source before target. Missing endpoints return typed errors; disconnected valid pairs return None/empty paths/empty passing points. Distances use usize and are independent of count overflow. Counts are exact u64 with checked_add, source=1 and unreachable=0; overflow aborts the count result and identifies source and first overflowing vertex in BFS reduction order. No enumeration, saturation, wrapping, floating counts or silent narrowing for count-only requests. Path enumeration and distance/passing/metric queries never compute counts, and therefore do not fail merely because another reachable vertex has too many shortest paths. Enumeration is output-sized and is never used by centrality or count APIs. Singleton paths return [[s]]. Endpoints are excluded from passing points, which use stable ascending vertex order.

For disconnected graphs, eccentricity is the maximum finite reachable distance (isolated vertex 0); diameter is maximum finite eccentricity (empty 0); center is every vertex achieving minimum finite eccentricity (empty []). These finite-component conventions explicitly match the consumer's reductions and avoid inventing infinities. Connectivity of the empty graph is true. Betweenness is endpoint-excluding undirected Brandes, normalized with global (n-1)(n-2); n<3 returns n zeros. Disconnected graphs still use the global vertex count. For n>=3 form the denominator without overflowing usize, e.g. `(n - 1) as f64 * (n - 2) as f64`; source, BFS stack and predecessor reduction order must retain exact old arithmetic order. Centrality may return PathCountOverflow; valid fixed mt base-space counts must be proved to fit.

## Worked implementation route

1. Add Cargo dependency/lock, src/graph.rs and lib.rs export; document graph invariants, failure boundaries and complexity. Use `Csr::with_nodes(n)` then `add_edge` for construction. In petgraph 0.8.3, from_sorted_edges requires symmetric arcs, infers size from endpoints and increments its undirected private edge counter per supplied arc. Do not use it blindly for isolates or unique-edge counts. Construction with add_edge is not claimed linear; canonical 228-node workload is small.
2. Compose `connected_components` (empty exception) and unit-cost `dijkstra` for finite usize distance labels. Never expose map iteration order. Read results into stable-index vectors. Distances and basic metrics need no DAG or counts.
3. Use `petgraph::visit::Bfs` over sorted CSR rows for exact legacy visit order. Scan outgoing rows in that order; record each child->parent event when dist[child] == dist[parent]+1. Build ephemeral `DiGraph<(), (), usize>` with all n nodes. Insert events in reverse event order so each node's reverse-insertion neighbor iterator yields the original predecessor-event order. Csr lacks IntoNeighborsDirected in 0.8.3, so it cannot directly satisfy all_simple_paths. Derived event construction and checked reductions are necessary composition glue, not a replacement traversal engine.
4. For paths only, use `all_simple_paths::<Vec<_>, _, RandomState>(&dag, target, source, 0, None)` then reverse each path. Special-case source=target and disconnected endpoints before enumeration. Never sort by reversed stable index: parents are BFS discovery order, not numeric order. Example source 0 edges [(0,2),(0,4),(2,5),(4,1),(5,3),(1,3)] yields target-3 parents [5,1] and paths [[0,2,5,3],[0,4,1,3]]. This test rejects the superficially plausible index-sort implementation.
5. For counts, traverse the BFS node order and reduce each node's DAG predecessors with checked u64 sums. For Brandes, use those exact counts, reverse BFS node order and original predecessor order, preserving `(sigma[v] as f64 / sigma[w] as f64) * (1.0 + delta[w])` and source-index accumulation order. Passing points use two distance vectors and equality checked without overflowing distance addition (e.g. da<=dab && db==dab-da). Arcs/two-step walks compose petgraph neighbor iteration; no parallel adjacency cache.
6. Add tests and a nonmusical README example usable from an extracted archive, plus history/provenance notes. Read current source and original fork rather than attributing graph code to the fork by assumption. Graph witnesses are current quintal/base_space.rs, distance.rs, geodesics.rs and centrality.rs; trace actual commits/authors. Preserve complete notices.

## Discriminating verification and exit

S01-S05 in ledger.md govern closure. Exhaustively enumerate every labelled simple graph through n=5, all ordered sources/targets; compare against an independent small matrix/Floyd distance oracle and independently enumerated simple paths filtered to minimum length. Compare exact ordered paths against legacy queue-parent recursion separately; mathematical set equality alone is insufficient. Cover empty/singleton/disconnected/trailing-isolate graphs, reversed duplicates, validation precedence, degrees/arcs/walk multiplicities and all centrality n<3 cases. Use a layered graph with 65 two-vertex layers to force u64 path-count overflow while a direct source-target distance/path query still succeeds. Count/centrality queries must fail explicitly; count-only checks must not enumerate paths. Verify small-graph centrality against rational endpoint-pair fractions within tolerance, alongside exact legacy bit parity where applicable.

Run stable and exact 1.91.0 formatting, warnings-denied Clippy, all-target/all-feature unit/integration/doctests and warnings-denied docs; include release graph tests. Package and inspect/extract provider on both compilers, check distributed graph source/tests/README/LICENSE/NOTICE, and run an independent nonmusical external client against each extracted archive. Keep registry availability and actual hosted checks separate. Do not run shared-tree tools. CC returns patch, exact private source identity, commands/exits, caller/history dispositions and proposed per-row closure; Sophie applies and pins the candidate; CDC independently reproduces before consumer dispatch.

## Applied guidance and readiness

Rust API-01 SHOULD: hide CSR/DiGraph parameters behind Graph; API-02 SHOULD and AP-02 AVOID: borrowed &[usize] view, slice constructor input; API-06 MUST: public types carry structural Debug. EH-01 MUST and EH-04 MUST: named recoverable validation/overflow errors. EH-02 SHOULD: mt's eventual invariant expect requires canonical-graph proof. AP-06 AVOID: graph storage stays private. PF-02 MUST: warnings-denied Clippy; PF-01/PF-03/PF-05: no unmeasured speedup claim, release measurements only if a real regression requires optimization. Domain guide paths are in cc-prompt.md.

### Assignment history

- v1.0 · 2026-12-24. Sophie approved CDC's design with two additions. Expose degree through CSR out_degree with bounds checking and reduce it into a sorted degree histogram, including isolates. Extend the existing CI release test command with --test graph. [First assignment](cc-prompt.md) · [Ledger](ledger.md).

- v1.1 · 2026-12-24. Closed locally after independent review. See the [evidence](closing-report.md) and [review](cdc-verification.md).
