# Project01 · Arc06 · Slice01 · CDC verification

**Accepted locally.** All S01–S05 criteria pass independent review and reproduction on 62ab685055a23771f5e443b04b2fdffa5b18e513, whose parent is 8e6cd5266a6b7bc0298403eef1754bc609b44ad7. No blocking finding or required correction remains. Musical adoption and assembled Arc06 acceptance remain pending.

Reviewed 24 December 2026 by the selected CDC, independently of CC and Sophie's integration. Shared repositories were read only. All exports, clients, targets, packages and reports are under /private/tmp/arc06-cdc.CZW5Sc.

## Inputs and scope

Read the issued plan, ledger and prompt at planning 45594772887a27d2e460240110b4f76442b3bb9d; paired Arc06 contracts; CC intake.md and final close.md at /private/tmp/arc06-provider-cc.YJAor4cq; the complete new implementation and tests; and every remaining changed-file diff. Checked the unchanged manifest/dependency, package boundary, relevant petgraph source and musical provenance.

Six files changed: src/optimisation.rs, src/lib.rs, tests/optimisation.rs, README.md, NOTICE.md and .github/workflows/ci.yml. No consumer, version or unrelated algorithm change is present. CC's final patch SHA-256 is 039baaa08dc4e4b5bdc1d0f7b98a87061e34bac50741fe4fc1ee318706bf83d2.

## Per-row decision

| Row | Independent evidence | Decision |
|---|---|---|
| S01 | Positional distance and assignment agree with u128 arithmetic, every target permutation and a count-based original-index rank map over 7,381 vector pairs. Unsorted positional/optimal distinction and duplicate identities are exact. | Pass |
| S02 | Length mismatch precedes arithmetic. Full i64 endpoints give valid u64::MAX. MAX + 0 succeeds, MAX + 1 fails. Losing-prefix overflow and overflow before a later empty layer are preserved. | Pass |
| S03 | Cartesian products match complete indices, weights and totals on 75,280 weighted/missing-edge graphs and 451,680 K queries. A separate stable recurrence matches 262,144 overflow queries. Singleton, zero K, empty/unreachable layers, duplicate positions, long ties and unrestricted K pass. | Pass |
| S04 | Weighted incoming petgraph stars genuinely drive extension. Public boundary, bounded heap/backpointers, callback behavior, docs, CI and credit meet scope. No full graph/path enumeration or K-sized reservation remains. | Pass |
| S05 | Both native/package histories and four source/extracted optimisation oracle runs pass. All 13 packaged Rust files match source. Both extracted prior graph clients pass. | Pass |

## Design review

The uncrossing inequality proves rank pairing optimal. Sorting (coordinate, original index) fixes duplicate ties; target indices are written in source order. abs_diff spans the full signed range; named errors and immutable owned records preserve a simple public boundary.

For a fixed destination, heap key (total, predecessor index, predecessor rank) gives the required reversed-index ties by induction: equal child totals on a fixed edge imply equal prefix totals, whose ranks already preserve colex order. The final key adds the final candidate. One initial state per candidate is retained before future costs are known. Every retained-prefix extension is checked before pruning. Reconstruction by subtracting prefix cost is exact after successful nonnegative checked addition.

The reused incoming star is O(previous width), with retained backpointers rather than a quadratic layered graph. Full paths are reconstructed only for selected outputs. No capacity is reserved from K. The 50-layer tied case and 128-layer singleton chain with usize::MAX K pass. The early second-width-zero check cannot mask overflow because no edge enters an empty first destination layer; later empty layers are processed sequentially.

Petgraph 0.8.3 documents directed incidences in reverse insertion order. Reversing the collected incidences restores ascending source traversal. Callback docs accurately state that a complete destination star is built before prefix arithmetic, so later predecessor callbacks can precede an overflow; later destinations/layers are not visited after error.

The residual checked ranking is justified. Petgraph k_shortest_path returns kth costs rather than complete path identities, uses ordinary addition and lacks the required tie/memory contract. Single-shortest-path algorithms cannot supply top K; all_simple_paths would enumerate the full population. The one-dimensional rank law needs no general weighted matcher. This is a scoped petgraph composition with a necessary custom reduction.

NOTICE preserves MIT attribution and links pinned musical witnesses. Read-only history checks confirm Duncan McGreggor's assignment and checked-harmonization lineage. README and rustdocs provide accurate nonmusical use and numeric/tie/callback contracts.

## Actual independent runs

Evidence is in verification/provider-62ab685. run.py and extra.py retain exact commands, working directories, exits and timings in corresponding .log/.json files; review-seal.json records source, oracle and patch identities. All recorded acceptance commands exited 0.

Stable was rustc 1.95.0 (59807616e); MSRV was exact rustc 1.91.0 (f8297e351), using /private/tmp/discrete-arc01.xXAbB7/rustup. Both passed fmt; locked denied all-target/all-feature Clippy; locked all-target/all-feature tests (36 unit/integration tests); 16 doctests; release optimisation tests and the full six-target CI release list; warnings-denied docs; actual verified cargo package --locked; source and extracted optimisation clients; and the extracted graph client.

Each optimisation run checked 7,381 assignments, 75,280 small-cost graphs, 451,680 K queries, 11 boundary groups and 262,144 overflow queries. These overlap and are not additive unique-path counts. The external nonmusical witness maps [10, 0, 10] to [9, 11, 1] with positional cost 21, mapping [0, 2, 1] and minimum cost 3.

The prior graph oracle independently checks Floyd distances, complete shortest paths/order, counts, incidences/two-step walks, endpoint-fraction centrality, score bits and overflow. Both extracted packages pass 1,100 graphs, 26,705 ordered pairs and 25,517 paths.

archive-seal.json records 19 files in each actual package. All 13 Rust files, original manifest, README, NOTICE and LICENSE match source. Immutable archived Cargo.lock retains registry petgraph 0.8.3 and checksum, inspected before patched client execution. Version and ordinary dependency remain unchanged. Compressed package hashes differ; the verified claim is identical source contents.

| Package | SHA-256 |
|---|---|
| Stable | c6f3910177b6ecd06a8ff2d60a9aadc8687cbdc8308e01e107899537bb4ad5ba |
| Rust 1.91.0 | a72c744ee62438a4773e42cb37646c6c78b9dddd10ebae0471ad8ece93242fc5 |

## Limits

No candidate command or cache unpack failed in CDC runs. CC retained an initial collapsible_if failure corrected before this candidate. The early probe for its not-yet-written close.md was not an acceptance failure.

No repository edit, publication, musical adoption, complete consumer matrix or arc closure is claimed. Those follow in the paired increment and separate installed-child review. Prepared adoption packets remain under d/slice02-optimisation-adoption and m/slice01-optimisation-adoption. Registry publication and the full fixes pass remain separate.
