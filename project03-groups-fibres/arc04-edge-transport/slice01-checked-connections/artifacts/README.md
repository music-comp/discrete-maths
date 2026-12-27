# Two Doors

[Listen to the string quartet](two-doors.mid) · [Read the Rust score](two-doors.rs) · [Check the musical data](catalogue.rs) · [Original walk](../../../../artifacts/four-returns/walk.txt)

**Listen for the cello at 33 seconds.** Its change from C3 to B2 is only a semitone. What happens to the other three players makes that moment interesting.

There are four phrases of four bars each. The quartet starts every phrase on C3 G3 D4 A4. The two middle parts trade the moving line with the outside players. Held notes stay tied across the changes. Give each successive chord two beats, then leave a full bar for the arrival and the breath before the next phrase.

| Start | Route and rule | Arrival time | Cello, viola, violin II, violin I |
|---|---|---|---|
| 0 s | Ascending, keep common tones | 9 s | C3 A♭3 F4 B4 |
| 12 s | Descending, keep common tones | 21 s | B2 F3 C4 A♭4 |
| 24 s | Ascending, keep the local index | 33 s | B2 F3 C4 A♭4 |
| 36 s | Descending, keep the local index | 45 s | B2 F3 C4 A♭4 |

The first and third phrases agree for their first six chords. The penultimate chord is C3 A♭3 E4 B4. In the first phrase only E4 rises to F4. In the third, **all four parts descend** by 1, 3, 4 and 3 semitones. The harmony still gains F and loses E. What changed was which player supplied the F. The viola gets it this time, while violin II takes C. The fourth phrase repeats the second, giving a check on what stayed put.

## Why the routes disagree

The [score](../../../../artifacts/four-returns/README.md) supplies a twelve-edge circuit of pitch sets. Starting at row 0, take rows 1 through 6, or take rows 11 down to 6. Both routes end at {C, F, A♭, B}. Matching a pitch set tells us where we are on the graph. It leaves the question of which voicing we arrive on.

Number four quintal states 0–3 and four quartal states 4–7 in **successor** order. The quartal seed stays at rank 4 and we reverse its other three predecessor indices. With common-tone carry, let P be the ascending route and Q the descending route. The map from the second arrival to the first acts at the destination. It is

`P ∘ Q⁻¹ = [1,2,3,0,5,6,7,4]`.

That is one scalar step on each family. For example, moving each note in B2 F3 C4 A♭4 to the next member of the destination collection gives C3 A♭3 F4 B4. This comparison works for all eight starts. With every edge carrying local index i to local index i, both routes instead give the same arrival and comparison is the identity.

This is a change of the edge rule. The graph, selected fibres and labelling stay fixed. The common-tone rule can be tested on the full first lap by joining the ascending route to the reverse of the descending route. The 49 physical rows of the original four laps then return to the opening state **one common octave higher**. Neither that octave nor an individual player's register is encoded in a permutation of the finite states.

## Register and verification

The [client](catalogue.rs) gets both ordered inversion families from mt-rs. It interleaves global state IDs across the 228 vertices and checks the candidate graph's arcs against BaseSpace. For each source voicing it tries each of the eight possible one-semitone single-part motions. Exactly one reaches the desired neighbouring pitch set. Across 600 edges, both directions and eight states that gives 9,600 checks. They cover unique target match up to a common octave, family, cost, exact inverse and commutation with scalar successor. It checks the global lifts of both rules at each step and the intermediate registered pitches against the archived walk.

Keeping an index fixed does not determine the octave. For each change in the miniature the score chooses the MIDI-valid common octave shift minimising the sum of absolute semitone changes, with the lower lift winning a tie. That choice leaves both common-tone phrases untouched. In the index-preserving phrases it avoids an artificial jump to the representative's stored octave. It does not optimise individual voices or search for a different local rank. These results apply to these two paths, the declared order and these selected states. The tests make no claim about perceived resolution.

## Replay

Use a clean discrete-maths checkout of `9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065` and a clean mt-rs export at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` (0.8.0). The published 0.1.0 remains mt-rs's dependency in the music client. The direct mathematics dependency comes from the unpacked candidate, which still declares version 0.1.0.

From this artifact directory substitute absolute paths for SOURCE, MT and a fresh OUT directory. Use a private scratch directory for TMP. Run once per toolchain with Rust 1.91.0 and stable 1.101.0, rustfmt and Clippy installed, and dependencies cached. The [matrix runner](matrix.rs) requires Cargo's offline cache. It reads [walk.txt](walk.txt), a byte-identical copy of the archived reference, beside [catalogue.rs](catalogue.rs). These are direct commands.

```text
rustc --edition 2024 matrix.rs -o TMP/matrix
TMP/matrix SOURCE OUT MT catalogue.rs
mkdir -p OUT/client/src/bin
cp independent.rs arc-probe.rs OUT/client/src/bin/
cargo run --offline --locked --manifest-path OUT/client/Cargo.toml --bin independent
cargo run --offline --locked --manifest-path OUT/client/Cargo.toml --bin arc-probe
cargo run --offline --locked --manifest-path OUT/client/Cargo.toml --bin actual-catalogue > OUT/phrases.txt
```

The [independent slice client](independent.rs) derives its expected motions by following literal edge arrays one point at a time. The [independent arc client](arc-probe.rs) checks comparison after independently relabelling each fibre, including 32,563 pairs of walks with common targets. The runner checks formatting, warning-denied Clippy and docs, tests in debug and release, package contents, actual README examples and the external catalogue run.

To replay the [quartet](two-doors.rs), copy it to `src/main.rs` in an independent binary crate with this manifest. Run `cargo run -- OUT/phrases.txt` inside the new crate with OUT replaced by the absolute path above.

```toml
[package]
name = "two-doors"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
midly = {version = "=0.5.3", default-features = false, features = ["std", "strict"]}
```

The program reads the generated MIDI back and checks all 112 voice positions, the 43 attacks, final releases and duration. The four markers are 12 seconds apart. Both toolchains produced identical MIDI bytes, SHA-256 `c42282349bb36db6d1814514de0c35843831cbc1b85dcdfea63ab6086773127c`.

For downstream compatibility, work in a separate disposable copy of MT. Cargo updates its temporary lockfile on the first command. The package tree must show the unpacked path. Run on stable.

```text
cargo --config "patch.crates-io.music-comp-discrete-maths.path='OUT/dist/music-comp-discrete-maths-0.1.0'" tree --offline -p music-comp-mt --depth 1
cargo --config "patch.crates-io.music-comp-discrete-maths.path='OUT/dist/music-comp-discrete-maths-0.1.0'" test --offline --locked --workspace --all-features
```

For the arc review's additional distribution check, package mt-rs in the disposable reference export with `cargo package --offline --locked -p music-comp-mt` and unpack its .crate into a separate directory. In a fresh copy of the generated external client, point the music-comp-mt dependency at the unpacked music-comp-mt-0.8.0 root. Set the path below to the same unpacked maths root as the direct dependency.

```toml
[patch.crates-io]
music-comp-discrete-maths = {path = "OUT/dist/music-comp-discrete-maths-0.1.0"}
```

Run `cargo generate-lockfile --offline` and `cargo tree --locked --offline --depth 2` inside that fresh client. Confirm a single mathematics package. Repeat the README tests with `cargo test --doc --locked --offline`, then run the catalogue and arc-probe binaries above in that client. This verifies both distributions together. The original catalogue replay retains the released reference's own dependency so the two checks answer different questions.
