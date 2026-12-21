# The Algebra and Geometry of Harmony

*Symmetry, voice leading and transport in discrete musical spaces*

[The Discrete Mathematics of Music](../README.md) · Preliminary research · 21 December 2026

**[Listen to Four Returns](four-returns/Four-returns.mid)** · [Follow the instruments](four-returns/README.md) · [Read the 49 voicings](four-returns/walk.txt)

A composer needs a short name for C3 G3 D4 A4. The name leads to a question about which inversions count as the same harmony. That question reveals a pairing of the voices. Following the pairs through a sequence of one-semitone moves brings the original harmony back in a different inversion. The music and the mathematics can be followed side by side.

## Reading order

| Study | Question | Result or decision |
|---|---|---|
| [1 · Naming the stack](01-naming-the-stack.md) | What does a player need to recover the voicing? | Coordinates for altered members, duality, slash bass, eight voicings, three jazz readings, parent scales and CLI examples |
| [2 · The two dyads](02-dyads-and-symmetry.md) | Why are eight of 24 orders admitted? | Opposite circular ranks, an order-eight stabiliser, the 16 remaining orders and the sextet's boundary case |
| [3 · Mathematics in mt-rs](03-mathematics-in-mt-rs.md) | How much did the library implement locally? | Source and dependency measurements, 14 orbits, 52 modes, metrics, paths and assignment |
| [4 · Returning in a different inversion](04-transport-and-holonomy.md) | What can a closed harmonic walk do to the voices? | A discrete connection, exhaustive checks, cyclic holonomy, a change-of-frame formula and a categorical reading |
| [5 · Rust library survey](05-rust-library-survey.md) | Which operations could a dependency supply? | Documentation links by field and a detailed petgraph comparison |
| [6 · Library direction](06-library-direction.md) | What could become reusable mathematics for music? | Duncan's three horizons, an extraction proposal, future research and pedagogy |

For a first seminar, begin with the listening score, play the first pair of chords in study 1, and use a square with C, D, G and A around its edge for study 2. For implementation research begin with studies 3, 5 and 6.

## Evidence and provenance

Duncan McGreggor developed Open Tone Harmony (OTH) through composition, experiments with stacks of fourths and fifths, the Tonnetz, scalar inversion and work with borrowed dyads. The notation and the studies here grew out of his discussion with Sofie (Codex). The [release source](https://github.com/music-comp/mt-rs/tree/df9fab8e69cd0fbfac0f8b19b6918215a60b3fcb) and executable checks provide the technical baseline. The observations about the sextet come from the composer. This collection records the mathematical results separately from hypotheses about listening and future engineering choices.

The references behind the approach include Dmitri Tymoczko's [The Geometry of Musical Chords](https://collaborate.princeton.edu/en/publications/the-geometry-of-musical-chords/), *A Geometry of Music* and [*Tonality: An Owner's Manual*](https://academic.oup.com/book/57582), and Richard Cohn's [work on neo-Riemannian transformations](https://academic.oup.com/book/12064). The finite experiments here concern the particular 0.7.2 OTH graph. No claim of historical priority is intended.

The original MIDI, the ordered walk and their generating and checking sources are archived in [four-returns/](four-returns/README.md). The [finite enumeration](check-harmony.rs) adds a check of the dyad criterion and all perfect-stack transpositions. The [reproduction script](reproduce.sh) ties these to the library's own assertions. The code is research material within the planning worktree. The two source libraries remain separate.

## Reproduce the results

Use a clean checkout of [mt-rs 0.7.2](https://github.com/music-comp/mt-rs/releases/tag/0.7.2) at `df9fab8e69cd0fbfac0f8b19b6918215a60b3fcb` or its README-only merge at `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`. The script accepts those two revisions and checks for tracked changes in the crates and Cargo files. Use a native Rust toolchain, Cargo, Python 3 with its standard library, Git, a POSIX shell and `cmp`. The recorded replay used rustc and Cargo 1.95.0 and Python 3.15.2. Cargo may need to fetch locked dependencies on a fresh machine.

From the `artifacts` directory run

```sh
sh reproduce.sh "$HOME/lab/music-comp/mt-rs"
```

When the dependencies are cached the replay also works with `CARGO_NET_OFFLINE=true`. It uses a fresh temporary directory and prints the path for inspection. It rebuilds the two standalone Rust probes, runs the eight OTH integration tests, regenerates the walk and MIDI, compares both byte for byte and checks the new MIDI with a separate reader. It leaves its temporary build directory for inspection. No changes to the mt-rs checkout are needed.

| Recorded check | Expected result |
|---|---|
| OTH integration suite | 8 pass, including independent interpretation of jazz suffixes |
| Generated symbols | 2,016 names, 76 rooted sets, 96 pure-stack jazz checks |
| Dyad criterion | 1,824 accepted of 5,472 orders, no disagreements |
| Graph | 228 vertices, 600 edges, connected, cycle rank 373 |
| Transport | 9,600 directed voicing checks across two families |
| Four laps | 49 rows including the start, ending at MIDI 60 67 74 81 |
| MIDI | Original bytes recovered, 13 attacks on each of four parts |

To explore interactively after building the [CLI](https://github.com/music-comp/mt-rs/tree/0.7.2/crates/mt-cli), use `mt oth orbits`, `mt oth modes`, `mt oth parent-scales` and `mt oth verify`. The last command reports a known step-multiset collision alongside the successful fibre/mode check. Those results are compatible. A multiset forgets order.

The checks are self-verification of preliminary research. Neither independent peer review nor a production migration has been undertaken.
