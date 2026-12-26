# Evidence at the Arc06 release tips

[Replay](README.md) · [Operations](operations.md) · [Every Rust path](population.md) · [Slice verification](../cdc-verification.md)

| Source | GitHub Arc05 baseline | Local Arc06 |
|---|---|---|
| discrete-maths | 0220731d96ba984ae447615925bac105fd734880 | 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae |
| mt-rs | 3f873eb2b849ec1ae3678ae3febfdf7c19613aef | 09f777b32b39348d1e1c0659b973f0aad0865f9f |

The Arc05 planning tips were db2a461fa9562351f75732909bd15425ed7686e7 and 9372b00200021e08fd63a2bc5586763e988521cb. [Both provider jobs](https://github.com/music-comp/discrete-maths/actions/runs/51979414061) and [all six adopter jobs](https://github.com/music-comp/mt-rs/actions/runs/51979418520) passed on the baseline releases. The planning branches have no push workflows. Results for the Arc06 commits below are local.

## Results that discriminate between implementations

* 7,225 finite row families and 3,280 score sequences agree with independent membership and extremum checks. A repeated key contributes once within one row. Equal rows retain separate positions. Cost includes empty rows, and temporary storage can reflect more ties than remain at the end.
* 384 single-note candidate queries across both families and their union returned 33,440 placements. No layer duplicated an identical physical tuple. The historical independent oracle compared all 384 lists, 4,389,760 three-note paths and 4,900 assignment pairs. The fresh oracle checked 142,086 ranked observations including tie cutoffs, invalid raw pitches, first missing placements and signed offsets.
* For A C D G A, both leading answers cost 22. The oboe’s move changes the first two increments from 3 and 3 to 4 and 2. The two MIDI takes preserve the identical bassoon, clarinet and flute parts. A separate midly reader checked both voiced sequences. The preserved Four Returns walk also rebuilt the original MIDI exactly. Its historical Rust reader matched all 52 attacks.
* All 28,224 ordered tonic and mode pairs gave 11,172 pivots. The full sequence of keys, spellings, chords and Roman readings matched the release transcript. A direct nested scan checked the indexed equality join.
* All 228 source profiles and 51,756 other-target rows retained the original order. There are 984 distance groups with a tied maximum. A fresh recurrence checked counts and a separate centrality check recovered all 14 orbit maxima. The production graph engine remains petgraph and its provider compositions.
* Each final native run matched 31 baseline outputs totalling 64,367,997 bytes. These include the CLI, graph and traversal corpus, dyad probes, ranked paths and errors, prior exercises, transport and exhaustive 10,668,000-input physical check. The two generated MIDI files were compared separately. Registration of the new pivot witness extended the baseline consumer with an additional Rust binary, using the original release exports.

## Local verification matrix

Each row passed separately on Rust 1.91.0, 1.95.0 and 1.101.0. Counts repeat shared tests across feature sets.

| Check | Passed per toolchain |
|---|---:|
| Provider with doctests | 71 |
| Optimised provider tests | 49 |
| Adopter workspace, all features | 1,131 |
| Library default | 1,035 |
| Library without defaults | 1,035 |
| MIDI | 1,041 |
| Serde | 1,057 |
| MIDI and Serde | 1,063 |
| Workspace examples | 34 |
| Standalone README and guide clients | 16 |

The exact final exports passed formatting, Clippy with denied warnings, rustdoc, guide target checks and package validation. All 67 guide links land on their baseline source text. The four full provider references in mt-rs agree. The full matrix restarted after a private test import and an implicit octave default were corrected. The final results include both corrections.

On Rust 1.95 provider line coverage was 94.23% and region coverage 94.03%. The new choice module measured 100% on both. The adopter workspace including its pinned dependency measured 95.82% lines and 95.62% regions. [LLVM inspection](diagnostics.rs) across eleven executables in each coverage tree identified three profile mismatches in hashbrown and foldhash and seven in memchr. None named code in either project.

Rust 1.91 and 1.95 staged all three packages together and verified extracted source bytes against the temporary staging inputs. The external consumer and CLI resolved the two extracted libraries. Their actual choice, oracle and CLI results matched the native outputs. A separate unpatched export with an empty Cargo home returned Cargo 101 because the crates.io index lacks music-comp-discrete-maths. Registry delivery stays open.

## Source accounting

The witness register recovers all 65 original files, 153 reference files, 155 at 0.7.3, 161 in the previous audit and 167 in current mt-rs. The provider has 20 Rust files. Seven commits in each repository cover the six arcs and the supplemental Arc03 compiler fix and matching pin. No Rust path vanished from either active line. The independent operation review covers where the calculation lives and why the caller still owns particular musical decisions. Active MIDI examples and event spans remain covered. Retired MIDI ratio and elapsed-time code remains subject to the recorded DM-05 and MT-05 decision.
