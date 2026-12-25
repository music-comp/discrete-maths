# Arc02 evidence · 25 December 2026

[Replay](README.md) · [Independent review](../cdc-verification.md)

| Source | Pushed and verified baseline | Local commit under test |
|---|---|---|
| discrete-maths | a46a747a0a2c6034a7114f6289bcb81bff37591f | d289b5e39af572d84fdafc9ba6f81d337f7ff028 |
| mt-rs | 885b0715ac20e323bef38575f7308e9ab3d0d433 | a14d71d15e627f5c074773c4616fb349b5ec3640 |

The four remote tips were checked directly. The two planning branches at 49533d05aef5e1c7448c7003309627e2950be823 and 1ebfc77e230ff934da6ccadad12b84987edda124 have no push workflows. [Both provider jobs](https://github.com/music-comp/discrete-maths/actions/runs/51831050970) and [all six adopter jobs](https://github.com/music-comp/mt-rs/actions/runs/51831057629) completed successfully on the baseline before local kickoff. Those results cover Arc01.

## Musical test

Holding C–G, there are eight shortest D–A to B–F♯ routes. Each takes six changes. The moving dyad at the fourth change is F–B♭ in every case. Deleting that vertex and testing connectivity removes every possible route. No other internal vertex has this property. Four approaches and two exits account for the eight ties.

D–A to E–A is a useful control. The sole shortest route passes through E♭–A. A longer route goes via D–B♭, E♭–B♭ and E–B♭ instead. The two examples are exercised against the staged crates in [held.rs](held.rs).

The independent program rebuilt 228 chords, 30 connected held views, 456 partner occurrences and exactly 600 distinct one-semitone edges, 50 across the octave boundary. Each edge belongs to exactly one view. By interval class the counts (views × vertices, edges, diameter) are 12 × (13,18,6), 12 × (16,20,8) and 6 × (18,24,8) for 4, 5 and 6. All 7,044 ordered queries were checked, including identity. The catalogue cannot exercise the adopter's disconnected-pair fallback dynamically. Disconnected graphs are covered in the provider and the adapter was inspected. Bad partners remain a distinct input error.

Across those 7,044 queries, 1,872 have a single-vertex separator or more. For 2,208, at least one internal vertex belongs to every shortest path but has a longer bypass. These counts need not be disjoint. [The symmetry probe](symmetry.rs) independently transformed each query under the 12 transpositions and 12 reflections and found the same mapped sets of paths and separators in all 169,056 comparisons. This is a finite regression check. Broader action APIs remain outside this arc.

## Delivery

The two clones started clean on their release branches. The coordinator verified exact archives on Apple silicon using stable Rust 1.95.0 and 1.91.0. Private Cargo homes and targets, offline copies of the registry index and cache and a scoped provider patch kept normal development settings untouched. The prior fixture outputs, the 20,736 ordered pitch-class inputs and four CLI examples match the baseline byte for byte. The hashes for orders.out and cli.out are respectively df6ec3d38cadf7b1706478d4600b1e9fc334d8093afaf6234da4ae5a6c9ad6cd and d4927c0736b29485bec9a627d5588f43fce4b1e43b5faf1289bd85d017742894. The three changed examples and the three previous ones ran against the candidate.

Both compilers passed 55 provider tests including doctests and 36 existing plus two new optimised integration tests. The mt workspace all-feature run passed 1,119 tests. The overlapping library configurations passed 1,023 default, 1,023 no-default, 1,029 MIDI, 1,045 serde and 1,051 combined tests. Format, denied-warning lint, documentation and all 67 guide links including 41 named targets passed.

Stable provider line coverage was 898/941 (95.43%). Integrated line coverage was 8,838/9,174 (96.34%), including 87/88 in held_dyad_space.rs. LLVM's single-thread profile diagnostics identified 12 provider-run and six integrated-run mismatches. All named functions came from dependencies (petgraph, hashbrown, foldhash or memchr). The separate early provider build reported nine such warnings and the same line coverage. The MIDI checks were run separately on both final study files and added to the replay.

The full matrix creates multiple provider rlibs when development and test profiles differ. The original client launcher expected exactly one. The revised replay creates a clean dev-only export for client compilation, verifies the same transcripts there and uses the separate instrumented builds for coverage. No rlib selection by filename order.

Both staged runs checked the three archives, dependency paths, package clients and CLI. The extracted held clients emitted identical musical data. The MIDI readback verifies 15 voicings, all three sustained spans and the note changes. The SHA-256 of the standard MIDI file is 865526731919c8badba331129053246302ac1efb013710ba8f93d6988d79206d.

**Registry remains open.** A separate unpatched stable make package-check on the exact adopter archive refreshed the crates.io index and found no music-comp-discrete-maths (Cargo 101, make 2). Recheck after provider publication and release lock resolution. No release version, manifest, lockfile, CLI or registry record changed. A future push must make the provider SHA available before the adopter workflow checks it out.
