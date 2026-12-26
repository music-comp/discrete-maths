# Between the fifths

[Listen to the woodwind sextet study](Between-the-fifths.mid) · [Client output](bridge.txt) · [Acceptance results](results.md) · [Project decision](../../closing-report.md)

The English horn and flute play three fifths. In the first phrase D–A arrives last. In the second, it sits between C–G and E–B. Can the same three sonorities make D–A sound like an afterthought in one order and a link in the other?

This 54-second study is a new example based on the dyads from Duncan’s sextet. Six parts share the material at concert pitch. The labels in the MIDI mark the sections. The tempo is 80 quarter notes per minute.

| Start | What to listen for |
|---|---|
| 0 s | C–G, E–B, D–A. Each dyad lasts three beats followed by a beat of silence. The first two have no formal chord together. |
| 9 s | C–G, D–A, E–B. D–A is one of seven possible connecting dyads. It is the only one giving two pure fifth stacks. |
| 18 s | Bassoon and first clarinet hold C–G, taking one breath together. Oboe and second clarinet walk from D–A to F♯–B, moving one voice a semitone at a time. At 24 seconds the moving pair reaches F–B♭. Every legal route between these endpoints with C–G fixed visits that pair. |
| 30, 36 and 42 s | The flute repeats D–A–E–B. Listen to the three lower voices on each first chord. All three answers converge on the second chord. The movement totals are 34, 35 and 35 semitones. The last two spend that extra semitone in different voices. |
| 48 s | The two pure parents, C G D A and D A E B, finally sound as full chords. |

## What connects the calculations

[bridge.rs](bridge.rs) derives a ranked connector, builds a route and checks explicit timed events. It takes the dyads into a chain of fifths, checks the action of I₉ on the opening set, selects a legal traversal and tests four bounded lifts. The chosen connector and E–B supply the harmoniser’s melody. [study.rs](study.rs) reads the route and ranked voices from that transcript. Instrumentation, tempo, rests, register for the moving dyad, dynamics and coda are compositional decisions. The graph cannot decide how a listener hears them.

[The independent symmetry client](equivariance.rs) tests which information survives all 24 pitch-class transformations. It compares connector and parent sets, allowing presentation order to change. [Its output](equivariance.txt) counts the common neighbours of all ordered pairs, including equal and overlapping dyads.

## Reproduce with Rust

Start with the [Arc06 Rust replay](../../arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/README.md). Prepare fresh candidate and staged directories for one compiler at a time. Keep its private Cargo home and target isolated. Use the same compiler for the following commands. Work in a scratch directory containing copies of the files here. Replace DM and MT with the absolute release worktree paths, DP and MP with the absolute planning worktree paths. Keep the original Git objects available. The original-pair directory must be new.

```text
rustc --edition 2021 -D warnings original.rs
rustc --edition 2021 -D warnings audit.rs
./original DM MT DP original-pair candidate
./audit DP MP candidate staged
```

[original.rs](original.rs) rebuilds the pre-project releases and compares the CLI and three research studies with the initial fixtures and the candidate. [audit.rs](audit.rs) verifies child records, package references and outputs. It installs the two Rust clients in the scratch client directories and compares their actual stdout to the transcripts here. The console reports a failure on any difference.

For the MIDI, copy the provider planning directory `artifacts/four-returns/check` into scratch as `check`. Use an unpatched Cargo home with the locked midly dependency available. Only the two specified binaries are required.

```text
mkdir -p check/src/bin
cp study.rs study-check.rs check/src/bin/
cargo run --locked --manifest-path check/Cargo.toml --bin study -- bridge.txt replay.mid
cmp replay.mid Between-the-fifths.mid
cargo run --locked --manifest-path check/Cargo.toml --bin study-check -- replay.mid
```

[Independent MIDI check](study-check.rs) reads the rendered file separately. [When F moves](https://github.com/music-comp/mt-rs/tree/1e20bdf1d8df3d25bf8c91c594a3acf51d110e59/project09-dyad-space-and-remaining-maths/arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts) is a complementary study of two tied paths with a common melody.
