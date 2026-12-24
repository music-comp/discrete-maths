# Project01 · Arc05 · Slice01 · Integration review

[Plan](slice-plan.md) · [Issued prompt](cc-prompt.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Decision

Accepted locally on 24 December 2026. Discrete-maths `e715c3c16e17875d72904c168fbb3c36b88381e6` → `8e6cd5266a6b7bc0298403eef1754bc609b44ad7`. CC's record follows the integration evidence. CDC independently checked the committed result. Sophie reviewed the implementation and reproduced the checks independently. The decision covers this slice only.

## Provider review

I checked CC's patch `81371b6c5c3546bbbddfddf91eaa98685b7075262870ca59d5d2e3c792f4c05d` against the base, applied it to the clean release worktree and reviewed the exported commit. The normal dependency is petgraph 0.8.3 with only std requested. The public boundary is an immutable, simple, unweighted graph. Endpoint validation precedes insertion. No second adjacency store exists. The empty graph, isolates, disconnected pairs, reversed edges and duplicate edges all have explicit tests.

The most important design decision is how to keep tied paths in their original order. Petgraph's unit-weight Dijkstra provides the distance labels. Its BFS visits equal-depth parents in discovery order. A temporary directed petgraph contains only child-to-parent edges that reduce the distance by one. Adjacency is inserted in reverse to recover the discovery order when iterated. The path iterator can then only visit shortest paths. In a six-vertex witness, parents arrive as 5 then 1. Sorting them changes the first route. The independent test checks both complete routes in order.

I asked CC to share the distance labels with the DAG construction. Counts use checked addition, and centrality uses reverse dependency accumulation with the original floating-point operation order. Neither enumerates the paths. These are the residual operations after composing petgraph, together with the finite reductions and validation policy. The overflow control has exponentially many tied shortest paths but ordinary finite distance.

## Reproduction

From a fresh git archive of the recorded provider I ran locked fmt, denied Clippy on all targets and features, tests including 14 doctests, release tests for all five integration suites, denied rustdoc, package inventory and package verification on stable and Rust 1.91.0. Both succeeded. I compared all five source modules, their tests, the crate root, README and licences with the packaged files. The two local archive SHA-256 values in toolchain order were 1a37faaea37a7d2e679a20546a602a22b5d2b139cde4286cce730b1b462368d9, 4bafdb09808c551992a0960b007b91348d712708fd9a9225b945107b0c61ae51. Each extracted crate supported external clients including the README Rust examples and the earlier modular, finite and traversal probes.

The [independent external client](artifacts/graph-client.rs) passed 1,100 labelled graphs on zero to five vertices and 26,705 ordered endpoint pairs per compiler. It uses closure for distances, powers of the adjacency matrix for counts and shortest-path fractions for scores. It also checks the six-vertex order witness, a 300-edge line and count overflow. To repeat, put that file at src/main.rs in a fresh edition 2024 binary crate. Set its music-comp-discrete-maths path dependency to the extracted package directory and run cargo run on each compiler.

The consumer and its musical acceptance remain separate. The following historical intake and proposal describe CC's pre-integration state.


## CC · Intake

### Provider Slice01 intake

Assignment: planning 52e16d9cd563e20d6cd126518e49a5f7d9a59d15, Project01 Arc05 Slice01. Read full issued prompt, slice plan, ledger and mt planning AGENTS.md. Read Project01 at bab2793 sections Scope and authority, Design and extraction rule, Adoption, proof and delivery, Completion and review; Project08 at 2bd7961 sections Outcome and authority, Paired development, Delivery sequence, Proof and release boundary. Read both complete Arc05 plans and ledgers. Read full provider manifest, lib.rs, NOTICE.md at e715c3c, and full mt base_space.rs, distance.rs, centrality.rs and geodesics.rs beginning through distances_and_geodesic_counts at 974b11e. Read required prompt-authoring intake/corrections and Rust API-01/02/06, EH-01–04, AP-01/02/06 and PF-01–05 guide sections. Earlier combined source output was truncated; required sections were re-read in bounded outputs. Source worktrees reported clean at e715c3c16e17875d72904c168fbb3c36b88381e6 and 974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c. Source archive at the former pin.

Petgraph 0.8.3 registry source: /Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/petgraph-0.8.3. Inspected Cargo.toml features, csr.rs 126–438 relevant constructors/insertion/slices, visit/traversal.rs 250–305 Bfs, algo/dijkstra.rs 1–145, graph_impl/mod.rs 608–660 and 880–953 edge/neighbor ordering, algo/simple_paths.rs 70–185, algo/mod.rs 136–152 connected_components. std supports needed operations. CSR sorted insertion preserves borrowed rows and isolates; from_sorted_edges does not independently establish symmetry or preserve trailing isolates. Bfs uses sorted CSR neighbor order; reversed insertion of child-to-parent DAG events preserves legacy predecessor visitation order with DiGraph's reverse edge-insertion order. CSR lacks IntoNeighborsDirected required for all_simple_paths.

History: at 20c9f2ad846eb3126106c44b4f8b80bb6873fed3 no quintal graph paths exist. git log --follow, blame -C -C and symbol pickaxe on 974b11e identify Duncan McGreggor for all current graph lines. BaseSpace introduced ae7796a, canonical input 89a727e; distance 1ab8433; geodesics 57fab14 and profile 073c5a3, refactor d2ce453; centrality 7ec728e, renamed 17870a9, normalized 2e8cf1f. cc84e27 moved paths; 87f3d08 and ed3680f validate/adapt carriers and operations. No graph code inherited at original fork. Full history queries retained in source Git object store.

Contract readback: Graph owns only indexed CSR; validate edges in input order, deduplicate reversals and retain isolates. Preserve ascending borrowed neighbors and legacy BFS parent-event ordering, which differs from sorting predecessor indices. Compose petgraph distances, BFS and a transient reversed DAG; counts checked u64 only for count and centrality requests. Distances and paths remain available on count overflow. Metrics use finite component distances and globally normalized endpoint-excluding Brandes. Mt owns musical decisions, wire, debug and narrowing, and remains untouched this slice. S01–S05 require independent exhaustive small-graph oracles, overflow controls, both compilers, extracted package/client and CI routing. All claims remain proposed until CDC review.

## CC · Implementation and proposed evidence

### Provider Slice01 · CC proposed close

Base e715c3c16e17875d72904c168fbb3c36b88381e6, exported from discrete-maths. Consumer remains 974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c. Private source /private/tmp/arc05-cc.WCe7DK0O/source. No shared worktree, index, config, commit or remote changed. Intake and contract readback are in intake.md.

#### Delivery

provider.patch SHA-256 81371b6c5c3546bbbddfddf91eaa98685b7075262870ca59d5d2e3c792f4c05d. Files .github/workflows/ci.yml, Cargo.lock, Cargo.toml, NOTICE.md, README.md, src/graph.rs, src/lib.rs, tests/graph.rs. Source file hashes are in source-sha256.txt, whose SHA-256 is 94a19d2eec337d9c0651a5c6bd2b1c97c85dc7e249631516600d1392c33bd4a8. A pristine archive was checked with git apply --check, applied, and diff -qr compared with source, all exit 0.

#### Proposed ledger dispositions

| Row | Evidence |
|---|---|
| S01 | Graph owns one private petgraph CSR. Its sorted borrowed rows, duplicate/reversed edges, isolates, validation precedence, predicate order and degree histogram are tested. Normal tree resolves petgraph 0.8.3 with std only. |
| S02 | All labelled simple graphs through five vertices and all ordered pairs checked against Floyd distances, exhaustive simple-path filtering, and historical queue-parent recursion. Six-vertex BFS-vs-index-order counterexample passes. Passing points and finite-component metrics tested. |
| S03 | Checked u64 counts, 65 two-vertex layers overflow at source 0 / vertex 129; distance, short path and passing query still succeed. Centrality explicitly errors. Small graphs compared to independently enumerated endpoint-pair fractions and historical Brandes arithmetic bit for bit. Empty, singleton and disconnected cases covered. |
| S04 | Ordered arcs, unique edges and two-step walks tested, including all small graph rows. README gives nonmusical station example. NOTICE records provenance and retains both MIT notices. Four graph files postdate fork; all current lines blame to Duncan McGreggor. |
| S05 | Both stable 1.95.0 and exact 1.91.0 passed final gates and extracted external clients. See gates-stable.log, gates-1.91.0.log and final-client-*.log. No hosted or registry claim. |

#### Gates

gates.sh ran cargo fmt --all -- --check, cargo clippy --locked --all-targets --all-features -- -D warnings, cargo test --locked --all-targets --all-features, cargo test --locked --doc --all-features, cargo test --locked --release --test graph, RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features, cargo tree --locked -e normal, cargo package --locked --list and cargo package --locked. All exit 0 on each compiler. Isolated CARGO_HOME links only the registry, CARGO_NET_OFFLINE=true, separate target directories. Stable 1.95.0 and 1.91.0 rustfmt/clippy available. Each has 31 unit/integration tests and 14 doctests, plus five release graph tests.

The final .crate files have SHA-256 1a37faaea37a7d2e679a20546a602a22b5d2b139cde4286cce730b1b462368d9 (stable) and 4bafdb09808c551992a0960b007b91348d712708fd9a9225b945107b0c61ae51 (1.91.0). Extracted contents compare identical across compilers. Source graph, tests, README, LICENSE and NOTICE compared byte-for-byte with each extraction. Independent clients built and ran against each extracted path with cargo run --locked, exit 0.

Initial cargo clippy found needless_range_loop in tests/graph.rs. The test iteration was corrected and all final gates rerun. Initial focused test ran before adding the legacy floating-point bit oracle; the final full gates include it.

#### History and operation dispositions

| Key | Witness and destination | Disposition |
|---|---|---|
| G01 | base_space.rs BaseSpace storage and construction, ae7796a / 89a727e, moved to Graph::new/from_predicate and CSR | Provider ready; mt owns legality, chord indices and wire format. |
| G02 | base_space.rs neighbors, degree, distribution and connectivity | CSR slices/out_degree, degree reduction and connected_components. Caller adaptation belongs to consumer slice. |
| G03 | distance.rs 1ab8433 distance, all distances, eccentricity, diameter, center | Dijkstra unit labels and finite reductions in Graph. |
| G04 | geodesics.rs 57fab14, profile 073c5a3 and d2ce453 | Bfs order, Dijkstra labels, reverse DAG and all_simple_paths, checked count reduction, metric passing. Musical profile buckets and orbit names remain in mt. |
| G05 | centrality.rs 7ec728e, 17870a9 and 2e8cf1f | Reverse DAG Brandes reduction, normalized with global denominator. Musical saddle and orbit rankings remain in mt. |
| G06 | oth_ridge_verify example adjacency / two-step walk analysis | Graph arcs and two_step_walks compose CSR rows. Orbit aggregation remains in mt. |

All four graph modules are absent at original fork 20c9f2ad846eb3126106c44b4f8b80bb6873fed3. git log --follow and blame -C -C identify Duncan McGreggor on all current lines; cc84e27 moved paths, 87f3d08 and ed3680f adjusted validation and finite operations. No implementation copied from the fork. The independent base-bound.py reconstructs legal sets and adjacency from mathematical rules and exhaustively traverses 51,984 ordered pairs. It reports 228 vertices, 600 edges, diameter 8 and maximum shortest-path count 1,136. This provides a count bound for the planned consumer, whose actual graph and scores still require independent comparison.

#### Remaining work

CDC must independently reproduce the actual candidate after Sophie applies and pins it. The consumer is untouched and its complete migration, package composition and musical replay remain open. No publication, version change or hosted CI was attempted.
