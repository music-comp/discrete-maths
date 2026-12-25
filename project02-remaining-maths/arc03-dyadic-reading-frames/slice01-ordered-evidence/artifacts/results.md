# Arc03 verification · 25 December 2026

[Reproduction](README.md) · [Slice review](../cdc-verification.md)

| Source | GitHub baseline | Local revision |
|---|---|---|
| discrete-maths | d289b5e39af572d84fdafc9ba6f81d337f7ff028 | 29e18aec828837c27ad007393bc532d0f360384b |
| mt-rs | a14d71d15e627f5c074773c4616fb349b5ec3640 | 821d5e854f67ec9f2289cd4169c21d19714fa469 |

Both pairs of Arc02 refs were pushed to GitHub in provider-first order. The planning tips 589830a83bb6be0b79764082f0f681959d681ff2 and e2d18efc5b5671e362bd59280828806b09323d31 had no push workflows. [Two provider jobs](https://github.com/music-comp/discrete-maths/actions/runs/51837781576) and [six adopter jobs](https://github.com/music-comp/mt-rs/actions/runs/51837789204) passed on the exact preceding release revisions. Arc03 was tested locally. There are no new release or publication claims.

## Results in musical terms

On the finite stack C G D A E B F♯, one offset leaves F♯ unpaired and one leaves C. The frame starting on C yields C⟨5⟩ and D⟨5⟩. The other yields G⟨5⟩ and A⟨5⟩. Every four-note window occurs once. The pure cyclic inputs traverse two disjoint orbits of six at each of 12 roots with each of two generators. The last pair in each orbit can connect back to the first.

Among the sextet landmarks D–A, A–E, E–B, B–F♯, all three adjacent comparisons fail to produce a four-note chord. The two stride-two comparisons recover D⟨5⟩ and A⟨5⟩. The generated frame supplies G–D without adding it to the four observations. Its appearance in bar 2 of the separate study is a real supplied event.

The six attacks in the study produce all 15 comparisons in chronological index order. Four are pure, four altered, five share a pitch and two remaining disjoint pairings have no formal edge. No supplied spans intersect. D–A is a possible connector between bars 1 and 4, yet the first matching event is bar 6. Its later appearance cannot turn it into a played dyad between them. When two D–A repeats are inserted between the endpoints in the control, both positions are retained.

The closing dyad completes a pure stack with either bar 1 or bar 4. In A, the same duo plays bars 1 and 6. In B, it plays bars 4 and 6. Both takes preserve all formal readings. The choice a listener makes between them is unmeasured.

## Source, clients and packaging

Rust stable 1.95.0 and 1.91.0 ran the locked tests on Apple silicon with private caches and targets. On each compiler 61 provider tests including doctests passed, plus 38 optimised tests in the existing release gate and two in the induced-graph suite. mt-rs passed 1,123 all-feature workspace tests. The overlapping library configurations passed 1,027 default, 1,027 no defaults, 1,033 MIDI, 1,049 serde and 1,055 combined tests. Both runs passed format, Clippy with warnings denied, documentation, 67 guide links including 41 named declarations, the public examples and the previous musical and CLI comparisons.

Stable line coverage was 951 of 994 lines (95.67%) in the provider and 9,073 of 9,409 (96.43%) in the integrated run. Both new adopter modules reached full line coverage, 108 of 108 for dyad_sequence.rs and 71 of 71 for reading_frames.rs. Nine provider profile warnings corresponded to dependency functions in petgraph, hashbrown and foldhash. The integrated diagnostic dump showed no mismatches.

The independent reference covered 46,398 finite partitions, 3,071 ordered-pair cases and index extremes, 8,645 orbit partitions, 624 generator inputs, all 900 ordered dyad comparisons and 36 timing combinations. It verified 30 ranked parent lists and 7,044 connector records with repeated occurrences. For 96 ordered pairings a legal four-note set exists under another partition. The original choice remained unaltered and those comparisons returned no formal chord.

All four pin references in three tracked files changed together. The old pin is absent. The regression comparisons retained exact outputs for 20,736 ordered pitch inputs, four CLI calls, 4,260 ranked lineages over 630 disjoint ordered pairs, the earlier held-dyad study and all three research fixtures. The separate development client avoids selecting among test and development builds. The draft borrow fix in the oracle predates both final replays.

An unpatched make package-check on a clean stable adopter archive contacted the crates.io index. Cargo exited 101 and make exited 2 because music-comp-discrete-maths is unavailable there. Both staged package runs used temporary manifest changes confined to scratch and checked the three archives, actual extracted dependency paths and packaged CLI. Recheck registry resolution and lock policy after publication. Neither source manifest nor lockfile changed.

Each extracted exercise used both libraries from the staged archives. The caller compared to the score rather than inferring voice assignments from note names. The MIDI files for A and B reproduced the source assignments, attack times, releases and programmes across both toolchains. Their SHA-256 digests are 68b0d957d5e0226c4720b38af31a589fd050a290956ae2713b358e608fdca228 and ad106ac7302e3f04b94b704a3b08d4ed3616cd2ba686eeafd66710478e4d5f79.

The local audio previews use system sampler instruments. Each distinct bar was rendered once. The shared bars are byte-identical, including the final attack. No audio is required to replay the Rust checks.
