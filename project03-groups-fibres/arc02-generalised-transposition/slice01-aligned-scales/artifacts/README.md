# Two Ways Home

[Play the 42-second MIDI study](two-ways-home.mid) · [Rust score](study.rs) · [Original Four Returns transcript](../../../../artifacts/four-returns/walk.txt)

## Listen for the bass

Four wind players open with C3 G3 D4 A4. The bassoon begins two little excursions to the same pitch-class collection. Follow the bass first, then listen for the other players finishing their notes as the new harmony comes in.

| Time | Alignment | What to listen for |
|---|---|---|
| 0–6 s | C3 goes to B2 | B2 F3 C4 A♭4. The same correspondence in reverse brings everyone back. |
| 6–12 s | C3 goes to C3 | C3 A♭3 F4 B4. The bass stays in place. |
| 12–36 s | Go out with C3 as the target origin and return with B2 as the source origin | Four exchanges pass the lead between players. The bass comes home on D, G, A and finally C. |
| 36–42 s | Hold the last arrival | The opening stack sounds one octave higher. The players release from the top down. |

Every individual mapping in the score uses **zero** degree offset. The first two excursions undo themselves. For the rest, B2 and C3 are neighbours in the middle collection. A note indexed as degree i above C3 has index i + 1 above B2. Reading the same arrival against that second origin on the way back therefore advances each player by one degree of the opening collection.

This deliberately changes the correspondence on the return leg. A consistent change of names on both legs would cancel. The piece compresses the two halves of the original [*Four Returns*](../../../../artifacts/four-returns/README.md) lap into two direct scale maps. The four return voicings agree with the original. Its intervening semitone route and its timing are different.

The score is in concert pitch, with bassoon, horn, clarinet and flute. A MIDI player supplies the timbres. The Rust score checks the four returns and reads back all 52 note attacks, their times, pitches, release pairing and final silence. It does not assess playback quality.

## Rebuild the MIDI

Use a scratch Rust 2024 binary crate with [study.rs](study.rs) as `src/main.rs`. In the manifest set the following two dependencies, adjusting the unpacked package path to your own output. Start in the scratch crate and run `cargo run --offline` with the dependencies cached. The program writes `two-ways-home.mid` to the current directory.

```toml
[dependencies]
music-comp-discrete-maths = { path = "../stable/dist/music-comp-discrete-maths-0.1.0" }
midly = { version = "=0.5.3", default-features = false, features = ["std", "strict"] }
```

## Reproduce the mathematical checks

[matrix.rs](matrix.rs) uses the Arc01 Cargo-based verification method, updated for the Arc02 package contents. It needs Rust with rustfmt and Clippy, Cargo's offline dependencies, the released maths crate, tar, the pinned code trees and a fresh scratch output directory per compiler. Use absolute paths. From the artifact directory, substitute real paths in these commands.

```text
rustc --edition 2024 matrix.rs -o /tmp/arc02-matrix
env RUSTUP_TOOLCHAIN=1.91.0 /tmp/arc02-matrix /path/to/discrete-maths /tmp/arc02-msrv /path/to/mt-rs /path/to/artifacts/catalogue.rs
env RUSTUP_TOOLCHAIN=stable /tmp/arc02-matrix /path/to/discrete-maths /tmp/arc02-stable /path/to/mt-rs /path/to/artifacts/catalogue.rs
```

The isolated [catalogue client](catalogue.rs) depends directly on the unpacked candidate. The 0.8.0 mt-rs tree at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` continues to use the published maths crate. Inspect the printed dependency tree. The scratch client resolves its lock offline so transitive patch versions may vary. Both clients use ordinary Cargo paths. The package version remains 0.1.0 during this arc.

## Results at e1fee0fc3559f1e62af88a8842e66174b1624f3b

- Rust 1.91.0 and stable 1.101.0 each passed 86 tests including rustdoc in each of debug and optimised profiles, plus 22 unpacked README cases. Formatting, warning-denied docs, Clippy and package verification passed. Both compilers rendered byte-identical MIDI files.
- For each of 228 actual chords and four representatives in each of two families, compare eight forward and eight backward jumps with repeated mt-rs operations. All 29,184 jumps and their inverses agree. Each of the 24 Arc01 pitch transformations was then applied to each representative. All 43,776 checks preserve the direction under translation and reverse it under reflection.
- Move each representative by every common octave keeping the input inside MIDI bounds and check both directions. There were 33,440 cases, including 912 expected range failures, with matching outcomes. These are input cases and can share the same pitches.
- The aligned midpoint checks compare both arrival voicings, 441 pairs of offsets and all four registered returns. These are endpoint tests. This arc does not compute an edge connection or search for a route.
- Run the [independent oracle](independent.rs) as a standalone Rust 2024 binary with just the package path dependency. It compares small-domain walks and extreme cases without reusing the production rank calculation. See the [independent slice report](../cdc-verification.md).
- A separate compatibility check substituted the unpacked archive into a disposable mt-rs 0.8.0 copy. From that copy, run the following with the same absolute path in both commands. Only the disposable lock changes. All 1,131 tests passed with zero ignored.

```text
cargo --config "patch.crates-io.music-comp-discrete-maths.path='/path/to/unpacked-candidate'" tree --offline -p music-comp-mt --depth 1
cargo --config "patch.crates-io.music-comp-discrete-maths.path='/path/to/unpacked-candidate'" test --locked --offline --workspace --all-features
```

The [fresh period-eight probe](arc-probe.rs) maps five voices between three collections. Copy it to the matrix output's `client/src/bin/arc-probe.rs` and run `cargo run --offline --locked --bin arc-probe` from that client. Its repeated negative note is intentional. The notes progress from (−3, 13, −8, −3, 3) to (1, 17, −4, 1, 6) and then (10, 26, 7, 10, 16). The two offsets −2 and +3 compose to the direct offset +1. The result also checks the carry of each individual voice.
