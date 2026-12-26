# Traversal and register evidence · 25 December 2026

[Replay instructions](README.md) · [Independent review](../cdc-verification.md) · [Slice report](../closing-report.md)

| Repository | Pushed Arc04 release | Local Arc05 release |
|---|---|---|
| discrete-maths | 1bfa7ed4e06366917add1433532d7e6c285614d9 | 0220731d96ba984ae447615925bac105fd734880 |
| mt-rs | 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 | 3f873eb2b849ec1ae3678ae3febfdf7c19613aef |

The paired planning tips 0fe25ccb40d20568e657368e8ca00f279c4d353c and f3f78955b117941fa12fb8b8f528260fbe69a765 were pushed alongside their releases. These planning branches have no push workflow. The release workflows completed at the indicated Arc04 revisions with [two provider jobs](https://github.com/music-comp/discrete-maths/actions/runs/51866248659) and [six adopter jobs](https://github.com/music-comp/mt-rs/actions/runs/51866252735) green before Arc05 started. All Arc05 results below are local.

## Where the maths went

Trace the musical sources in mt-rs and the reusable operations in discrete-maths. The abbreviated revisions identify earlier lines of work in their respective Git histories. No history was rewritten in either release worktree. These are new generalisations using the existing dependencies. The musical sources, inherited code, credits and historical experiments remain in place.

| Earlier code and policy | Reusable operation | Current caller and evidence |
|---|---|---|
| mt-rs c5b8af8, quintal/stack.rs, ordered selection | traversal::DirectedPaths uses petgraph::algo::all_simple_paths with source and sink. The interior has exactly N vertices. | select_stack supplies family-specific intervals and retains the first lexical answer. [Oracle](oracle.rs) and Project08 stack-check.rs verify the choice. |
| mt-rs 04617a1 and f723791, voiced types and fibre operations | geometry::project, lift and lift_steps build on cyclic validation, neighbour displacements and finite::try_chain. See also discrete-maths e715c3c. | quintal/types.rs and fiber.rs, duality.rs and quartal/voicing.rs. [Comparison](compare.rs), all-voices.rs and [geometry client](geometry.rs) check both directions. |
| mt-rs e21204c, 974b11e and ed64cf7, interval construction and symbol voicing | geometry::align translates the tuple in widened arithmetic. The caller specifies the anchor, target and inclusive bounds. | quintal and quartal constructors and oth/mod.rs retain scientific pitch conversion, step validation and choice of bass. Both root constructors and symbol placement appear in the comparison. |
| mt-rs df9fab8 and 7c89f63, spacing and harmonisation | geometry::representative removes a common multiple of the period. Alignment also works from the final voice. | oth/identify.rs compares representatives. harmonize/candidates.rs distinguishes an absent placement from a malformed target. Project08 voices.rs and the harmonisation tests check ranked results. |

The two 4,096-entry musical tables are initialised separately, once per family. Each enumerates 495 combinations. Only 228 masks in each family admit a path. Trying alternate traversals independently in quartal order gives 13 choices that differ from reversing the first quintal stack. A root derived from the quintal choice must retain that provenance. A general directed graph can have factorially many full paths. The iterator lets the musical caller stop with the first answer.

## Cross-checks

* [oracle.rs](oracle.rs) tests lexical enumeration on 66,067 directed graphs through four vertices including self-loops. It also checks signed geometry, every four-element pitch-class set and 41,905 sampled physical inputs. Counting all paths alone would miss a change of the first answer.
* [compare.rs](compare.rs) prints old and new public answers, failures and intermediate states for 495 sets including 17,100 successful physical placement checks. The earlier stack and placement clients exercise recipe validity, selected orders, both dual policies, physical spacing and candidate order.
* The separate exhaustive client visits all 10,668,000 strictly increasing MIDI quartets. This includes 4,266,890 with repeated classes. There are 3,494,016 complete bidirectional cycles. Precisely 471,849 inputs would incorrectly fail if the four-state upward cycle tried an extra step. At [96, 103, 110, 117] the third destination ends at 127 and the fourth attempts 129. The [diagnostic consumer](errors.rs) checks that exact cause even with the largest representable step count.
* [Four Returns](../../../../artifacts/four-returns/walk.txt) exercises 228 vertices, 600 edges and 9,600 directed voicing checks. Its cycle rank is 373. Each group of twelve one-semitone exchanges in this particular walk reaches the same voicing as a single forward lift. At 0, 8, 16, 24 and 32 seconds the bass goes C, D, G, A, C. The opening spacing returns an octave higher. A direct lift says nothing about which intermediate path was taken. This is an executable example, with no general claim about perceptual resolution or gauge transport.

## Baseline equality

All comparisons use unchanged source clients across the indicated Git exports. The replay also keeps the ordered dyad and CLI output, held paths, reading frames and finite actions from the previous arcs. SHA-256 identifies the retained output.

| Transcript | Lines | SHA-256 |
|---|---:|---|
| compare.rs | 49,906 | 7f2b29559f8fa8ad4e1b53eaea3241a72d2ecb89bd195ab45b39d41795815724 |
| stack-check.rs | 10,874 | efde3f7664364e7fc32303df5d986265b1cc364bc827d3e33f3a625f011d7212 |
| voices.rs | 6,161 | fcc59f8569cf2a1a3e4907b994e6bb5866eb0d9a85f0f85fbe2055031fb228d0 |
| transport.rs | 50 | fff984696df138559666f633445ca7e04984794f95c4706a7c2fdb69f016fe29 |
| Four-returns.mid | binary | 31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0 |

## Delivery

These counts include shared tests repeated under different configurations. The two older toolchains run 38 provider tests under optimisation plus eight in induced, finite_actions and geometry. The new compiler also runs the provider unit test under optimisation.

| Run | 1.91.0 | 1.95.0 | 1.101.0 |
|---|---:|---:|---:|
| Provider with doctests | 69 | 69 | 69 |
| Optimised provider | 46 | 46 | 47 |
| Workspace all features | 1,129 | 1,129 | 1,129 |
| Library default | 1,033 | 1,033 | 1,033 |
| No defaults | 1,033 | 1,033 | 1,033 |
| MIDI | 1,039 | 1,039 | 1,039 |
| Serde | 1,055 | 1,055 | 1,055 |
| MIDI and Serde | 1,061 | 1,061 | 1,061 |

Formatting, Clippy, rustdoc, the three new README clients and prior examples passed. The guides passed checks for 67 line links and 41 named declarations. The separate [anchor comparison](anchors.py) retained all 55 baseline declarations including methods and types. The four adopter references agree on the full provider revision.

On Rust 1.95 the provider measured 94.01% line and 93.82% region coverage. The adopter workspace including its pinned provider measured 95.81% line and 95.68% region coverage. The provider geometry module measured 81.06% line coverage. The native report left error formatting and source methods uncovered. The additional staged errors.rs run exercised those separately and is excluded from the percentages. The LLVM diagnostic pass on ten provider executables identified seven profile mismatches in petgraph, hashbrown and foldhash. Eleven workspace executables yielded seven mismatches in memchr. None named project code.

The initial replay on 1.91 and 1.95 rebuilt identical MIDI but the separate MIDI reader inherited the unused workspace patch. Cargo would have recorded this in its lockfile. The corrected script isolates the reader's Cargo home. Both runs resumed from MIDI generation on the same exports with the original reader lock intact, followed by the optimised exhaustive scan.

Both earlier toolchains checked extracted packages for music-comp-discrete-maths 0.1.0 and music-comp-mt 0.7.3, including the external composition and diagnostic consumers. Toolchain 1.101.0 independently checked the native workspace, packaged the provider and ran geometry, oracle and comparison clients. A fresh export of the final mt-rs revision with an empty Cargo home and no patch failed make package-check with Make exit 2 and Cargo 101 because the crates.io index had no matching music-comp-discrete-maths. Registry-only delivery remains open until publication. No version was changed or published.

## Why a transposed set can pick a different stack

Take C, D♭, F♯ and G. Choose the lexically first legal quintal stack and reverse it. Compare that with choosing the lexically first legal quartal stack directly. Then repeat the calculation after moving the set up five semitones.

| Set | First quintal | Its reverse | First quartal |
|---|---|---|---|
| {0, 1, 6, 7} | 0 6 1 7 | 7 1 6 0 | 1 7 0 6 |
| {0, 5, 6, 11} | 5 11 6 0 | 0 6 11 5 | 0 6 11 5 |

The first quartal word in the top row transposes to **6 0 5 11**. It remains legal. The lookup on the transposed set picks **0 6 11 5** instead. The interval test commutes with transposition, but the ordering of integers starting at C changes when notes wrap around the octave.

There is a stronger obstruction for this particular set. Transposition by six semitones exchanges C with F♯ and D♭ with G. It fixes the unordered set S. Suppose a function f selecting one ordered traversal from each set satisfied f(T₆ S) = T₆ f(S). The left side equals f(S), so every position of the chosen word would have to be fixed by T₆. No pitch class is. This rules out a single such selector on the whole domain. It leaves us free to carry the composer's chosen stack along with the transposition or to keep all legal readings.

[choices.py](choices.py) enumerates permutations independently and compares the two musical rules against all 495 sets in [the transcript](compare.rs). The 13 differences are distributed across three transposition classes. Representatives are the least sorted tuples under transposition. Denominators count distinct sets.

| Representative | Different selections | Class size |
|---|---:|---:|
| 0 1 6 7 | 5 | 6 |
| 0 2 4 8 | 4 | 12 |
| 0 2 6 8 | 4 | 6 |

This check passed against the original release pair and all three new toolchain transcripts. After replay.sh, use the `record` directory from the [replay instructions](README.md).

```bash
after=$(awk 'NR==1 {print $3}' "$record/clients.log")
python3 "$a/choices.py" "$after/compare.out"
```
