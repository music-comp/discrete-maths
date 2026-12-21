# 5 · Rust libraries for the discrete mathematics of music

[The Algebra and Geometry of Harmony](README.md) · Documentation survey · 21 December 2026

The motivating question was which mathematics we should implement ourselves, which we could delegate to existing Rust projects, and which existing implementations could check ours. The [source inventory](03-mathematics-in-mt-rs.md) found no specialist mathematics dependency in mt-rs 0.7.2. The following packages are **candidates**. We read public documentation. The replay exercises mt-rs and midly. It does not certify compatibility, licensing, numerical correctness, maintenance or performance of the candidates.

## Coverage by field

The original discussion rated graph support excellent, most common discrete operations good, and several specialist fields sparse. These are impressions of coverage for this application. They provide no individual crate with a quality rating. Links marked `latest` can change.

| Field | Original impression | Concrete Rust options | A useful first comparison |
|---|---|---|---|
| Modular arithmetic | Good | [modtype](https://docs.rs/modtype/latest/modtype/) supplies modular integers | Negative input, inverse translation, explicit wrap counts, modulus 12 with nonunits |
| Finite sets | Good | [fixedbitset](https://docs.rs/fixedbitset/latest/fixedbitset/) and [sim-lib-pitch-set](https://docs.rs/sim-lib-pitch-set/latest/sim_lib_pitch_set/) | Compare all 4,096 twelve-class masks against a simple `u16` representation and ordered sets |
| Combinatorics | Good | [itertools](https://docs.rs/itertools/latest/itertools/trait.Itertools.html) has combinations and permutations | Check stable ordering, empty inputs and allocation against the 495 quartets and 24 orderings |
| Groups and actions | Available | [algebraeon-groups](https://docs.rs/algebraeon-groups/latest/algebraeon_groups/) covers permutation groups, composition tables and free groups | Reproduce the 14 orbits, stabilisers and order-eight dyad subgroup from generators |
| Musical transformations | Specialised | [rstmt-nrt](https://docs.rs/rstmt-nrt/latest/rstmt_nrt/) addresses neo-Riemannian triads, [sim-lib-pitch-set](https://docs.rs/sim-lib-pitch-set/latest/sim_lib_pitch_set/struct.SetClass.html) addresses normal and prime forms | Check P, L, R on all major/minor triads and document tie conventions for set representatives |
| Graphs | Excellent | [petgraph](https://docs.rs/petgraph/0.8.3/petgraph/), [rustworkx-core](https://docs.rs/rustworkx-core/latest/rustworkx_core/), [graphrs](https://docs.rs/graphrs/latest/graphrs/) | Prefer petgraph for representation and operations. Check specialised algorithms against the same graph |
| Metric geometry | Good for graph metrics | [petgraph distances](https://docs.rs/petgraph/latest/petgraph/algo/dijkstra/fn.dijkstra.html), [pathfinding](https://docs.rs/pathfinding/latest/pathfinding/) | Compare registered, circular and graph distances separately |
| Optimal transport | Available for assignment | [Minimum-cost Kuhn–Munkres](https://docs.rs/pathfinding/latest/pathfinding/kuhn_munkres/fn.kuhn_munkres_min.html) | Compare assignment costs with sorted one-dimensional matching and brute-force permutations |
| Dynamic programming | Good adjacent support | [Yen's K shortest paths](https://docs.rs/pathfinding/latest/pathfinding/directed/yen/fn.yen.html) and [petgraph algorithms](https://docs.rs/petgraph/0.8.3/petgraph/algo/index.html) | Compare complete ranked paths on tiny layered graphs. Count, distance and path output are different contracts |
| Fibre geometry and discrete connections | Specialised | [sheaf-spectral](https://docs.rs/sheaf-spectral/latest/sheaf_spectral/connection/index.html) describes a connection Laplacian on graph vector bundles | Represent the four rotations by permutation matrices. Measure the cost of leaving finite-set coordinates |
| Algebraic topology | Available | [persistent-homology](https://docs.rs/persistent-homology/latest/persistent_homology/index.html) covers simplicial complexes, filtrations and boundary reduction | Check graph cycle rank and the effect of filling a proposed square. Record the coefficient field |
| Musical topology | Exploratory | [topo-sonata](https://docs.rs/topo-sonata/latest/topo_sonata/) represents chords by simplices | Compare a pitch-vertex complex with a chord-vertex graph. The same musical data can give very different homology |
| Discrete differential geometry | Specialised | [dexterior](https://docs.rs/dexterior/latest/dexterior/) offers discrete exterior calculus on meshes | Check whether a musically meaningful choice of faces and orientations justifies a mesh |
| Gauge theory | Specialised | [lattice-qcd-rs](https://docs.rs/lattice-qcd-rs/latest/lattice_qcd_rs/) studies lattice gauge physics | Study link orientation and loop composition. Its physical group and dynamics differ substantially from finite cyclic transport |
| Category theory | Limited direct fit | [cova-algebra](https://docs.rs/cova-algebra/latest/cova_algebra/category/index.html) defines a category trait. [higher-cat](https://docs.rs/higher-cat/latest/higher_cat/) describes itself as a functional-programming proof of concept | Exercise identity, composition and inverse laws on paths first. See whether abstract traits simplify the examples |

A binary mask is particularly attractive for testing finite pitch sets. A mask collapses repeated classes and loses order. Never use it alone as the representation of a spelled chord, ordered stack or registered voicing. Similarly, a package computing homology over a field of two elements cannot by itself recover an order-four holonomy. Record the mathematical carrier along with the method.

## The petgraph opportunity

The goal is to replace as much general graph code as possible. The [petgraph 0.8.3 algorithm index](https://docs.rs/petgraph/0.8.3/petgraph/algo/index.html) establishes coverage for many building blocks. Here is a concrete starting comparison against the [quintal implementation](https://github.com/music-comp/mt-rs/tree/0.7.2/crates/mt/src/quintal). Keep the 0.7.2 implementation available as a reference while evaluating replacements.

| Current operation | First candidate | Specific comparison |
|---|---|---|
| Vertex/edge storage, endpoint lookup, neighbour visits | [Undirected Graph](https://docs.rs/petgraph/latest/petgraph/graph/struct.Graph.html) with a map between values and node indices | Preserve lexicographic public order, isolated vertices and one undirected edge per legal pair. Guard against parallel insertion |
| Connectedness | `connected_components` | One component for OTH. Define and test empty and disconnected general graphs |
| Traversal and single-source distances | [Bfs](https://docs.rs/petgraph/latest/petgraph/visit/struct.Bfs.html) or [dijkstra](https://docs.rs/petgraph/latest/petgraph/algo/dijkstra/fn.dijkstra.html) with unit cost | BFS visitation order alone omits distances. Test all source/target pairs with ties |
| All distances, eccentricity, diameter, centre | Repeated distance maps or `floyd_warshall`, followed by reductions | Preserve absent distances and specify disconnected conventions. Compare radius, centre and all local eccentricities |
| All shortest paths, counts and passing vertices | Distance labels plus all edges advancing one layer, backtracking or summing over that directed acyclic graph | A single shortest witness loses ties. Enumerating every simple path before filtering can be prohibitive |
| Betweenness | [rustworkx-core centrality source](https://docs.rs/crate/rustworkx-core/latest/source/src/centrality.rs) on petgraph, and [graphrs betweenness](https://docs.rs/graphrs/latest/graphrs/algorithms/centrality/betweenness/fn.betweenness_centrality.html) as a comparison | Check node versus edge scores, endpoint exclusion, undirected normalisation and equality within a declared tolerance |
| Harmonic path search | Weighted layered graph with explicit reconstruction | Preserve K distinct answers and colexicographic tie ordering. A Kth distance alone loses the performances |

The particularly useful lead is [rustworkx-core](https://docs.rs/rustworkx-core/latest/rustworkx_core/). Its documentation illustrates vertex betweenness with petgraph. Check that the resolved petgraph types and versions agree before designing an adapter. We have not established a direct petgraph equivalent for every specialised query. Record each remaining gap precisely.

### A fair test of a replacement

1. Freeze the 228 sorted vertex values, 600 unordered edges, 1,200 directed neighbour entries and the current serialisation contract. Reconstruct adjacency from three shared tones and one semitone of movement independently.
2. Compare all $228^2=51{,}984$ ordered source/target distances and shortest-path counts, including self paths. Check every vertex's eccentricity, all centre members, all passing sets and centrality values. Compare full enumerations where affordable and preserve path order where callers depend on it.
3. Include a line, triangle, equal-cost diamond, disconnected graph, empty graph, singleton, and a graph with a symmetric tie. A diamond catches implementations that silently drop a parent. Define overflow behaviour on graphs far larger than OTH.
4. Confirm the four-lap musical example and fibre checks still pass. Because BFS can choose another valid shortest route, distinguish the archival requirement of reproducing this piece from the mathematical requirement of finding a minimum.
5. Check versions, features, licence, maintenance, minimum Rust version, dependency footprint, deterministic output, runtime and allocation cost in representative builds. Compare independently implemented answers, especially on ties and normalisation. Record which code disappeared and why any local algorithm remains.

The [library direction](06-library-direction.md) places this work after the initial extraction. Consulting the upstream interfaces early can prevent a home-grown abstraction from making the later switch harder.
