# Project05 · Replaying the acceptance checks

28 December 2026 · [Assignment](assignment.md) · [Ledger](../../ledger.md) · [CC return](cc-return.md) · [CDC review](sol-review.md) · [Independent verification](../../cdc-verification.md)

## Counterflight

[Listen to the MIDI](Counterflight.mid) · [Rust score and decoder](counterflight.rs) · [The two ascents](../../arc03-registered-returns/artifacts/README.md)

Put the strings to the left and the winds to the right. The cello, viola and two violins begin on C3 G3 D4 A4. The bassoon, clarinet, oboe and flute have the same chord an octave higher. Every eighth note, one string rises a semitone and one wind descends a semitone. At the end the two quartets have exchanged their chords.

Listen for **A4 at the halfway point**. The second violin and oboe meet there. The viola and clarinet miss one another by a semitone, as do cello and bassoon. The violin above them and the flute are a whole tone apart. This is the only step at which the sum of the four corresponding pitch distances falls to four semitones. The two chords never coincide.

| Moving step | Strings, low to high | Winds, low to high |
|---|---|---|
| 0 | 48 55 62 69 | 60 67 74 81 |
| 24 | 55 60 69 74 | 54 59 69 76 |
| 48 | 60 67 74 81 | 48 55 62 69 |

The score takes the bowed parts directly from the two verified Arc03 MIDI files. The strings follow the reference route and the winds read the alternate route backwards. The constant sum of 516 gives a mean MIDI note number of 64½ at each of 49 arrivals. That claim concerns the written pitches at the arrivals. Timbre, articulation and dynamics can shift what the ear attends to. The decoder reads back all 104 attacks and their releases and reconstructs both parts. Twelve bars in 6/8 take 28.98 seconds.

## Distribution

Release `5b3152b6b2e8106d32ba92b1be94a692fd15cd41` · tree `796a6f4c5c4c437537346570e693586a15bb00eb` · [hosted CI](https://github.com/music-comp/discrete-maths/actions/runs/52359243298). The archive still declares 0.1.0. Identify it by source and digest.

| Local Rust compiler | SHA-256 of music-comp-discrete-maths-0.1.0.crate |
|---|---|
| 1.91.0 | `9e84cd0f8061eb238cc0c799d424981c88cb386cac5dadc9690aa34c3cee3d5e` |
| 1.101.0 | `55ee0863a922643c22cc654f3f49602b6953e2e52cf326155b79664c986d58b0` |

[Stable transcript](stable.log) · [Minimum compiler transcript](msrv.log) · [Downstream transcript](downstream.log). Local paths in the logs are abbreviated.

The unpacked contents match across compilers, excluding generated target directories. Each local matrix checks format, locked Clippy with warnings denied, all features in debug and release (95 unit and integration tests plus 34 rustdoc tests per profile), docs with warnings denied, package inventory, package verification, VCS identity, source, examples, tests, README and credit. The workflow names every integration target for release testing. The external consumer runs 30 README tests. The original example emits the same 563 bytes from source and package. Comparing `9c5ac78` with the release tree shows no changes to examples, Cargo manifest, lockfile, licence or notices.

Run [suite.rs](suite.rs) once per toolchain with a clean, pinned release checkout and a new output directory. The Git object for Project04 `7b48ba9` must also be available locally. Cargo needs the dependencies cached, including midly 0.5.3. From this directory, with `RELEASE` pointing to the absolute release checkout, use the following commands. Use a fresh directory name for a repeat run.

```text
rustc --edition 2024 -D warnings suite.rs -o /tmp/p05-suite
/tmp/p05-suite "$RELEASE" "$(cd ../.. && pwd)" /tmp/p05-result
```

The runner builds the three existing Rust drivers, unpacks the distribution, stages ordinary external binaries, verifies the two preserved inputs against the planning archive, runs the [original direct calculation](../../../artifacts/check-musical-transport.rs) on the packaged files and compares all five generated MIDI files byte for byte. The new [composition](composition.rs) and [D3 check](d3-check.rs) run in both profiles. The latter brings the pinned D3 module into a separate consumer binary only. The production package requires neither planning files nor mt-rs.

All three new acceptance binaries pass Clippy with warnings denied in isolation on both toolchains. An extra 1.91.0 lint of the synthetic README library found two pre-existing redundant `fn main` wrappers. [DM-10](../../../project01-extract-general-maths/backlog.md#dm-10--simplify-two-readme-examples) records a tested documentation cleanup.

For the downstream control, export mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` with Git archive into a new disposable directory. Compile [downstream.rs](../../../project03-groups-fibres/arc06-lifted-search/slice02-four-returns/artifacts/downstream.rs) with Rust 2024 and pass the absolute export and `/tmp/p05-result/run/dist/music-comp-discrete-maths-0.1.0`. On stable, Cargo resolved the single local provider through the 0.8.0 library and CLI. All 1,131 workspace tests passed with all features. No consumer source was migrated.

## Integer lifts

[Arc01 matrix](../../arc01-integer-lifts/slice01-integer-lifts/artifacts/matrix.rs) · [Physical trace](../../arc01-integer-lifts/artifacts/main.rs) · [Validation and arithmetic tests](https://github.com/music-comp/discrete-maths/blob/5b3152b6b2e8106d32ba92b1be94a692fd15cd41/tests/integer_lifts.rs)

Checks include inverse offsets at the arriving rank, malformed lifts, empty fibres, noncommuting permutations and boundary failures. The new client generates its acting group from a lifted triangle’s permutation. A finite identity witness agrees with zero, two and four laps. Their registered heights from 7 are 7, 8 and 9. The client checks the witnessed rank against the traced goal and recovers its six-edge shortest path under forward-only motion.

## Complete witnesses

[Arc02 replay](../../arc02-transporters/slice01-transporters/artifacts/replay.rs) · [T/I computation](../../arc02-transporters/slice01-transporters/artifacts/eight.rs)

Two generator orders give the same counts for the S₄ pairing action. A wrong-side coset calculation fails on 48 of 72 cases. Independent enumeration on all 228 sets recovers 5,472 witnesses across 51,984 ordered pairs. Their multiplicities and opening traversal are recorded in TL07.

## Registered returns

[Arc03 replay](../../arc03-registered-returns/slice01-registered-returns/artifacts/replay.rs) · [Physical reconstruction](../../arc03-registered-returns/slice01-registered-returns/artifacts/registered.rs) · [Independent oracle](../../arc03-registered-returns/slice01-registered-returns/artifacts/oracle.rs)

All 9,600 directed states, 2,984 signed predictions, 64 transporter queries, 36,450 algebra and coordinate checks and 4,950 distance queries passed. With the stated representatives 290 directed edges have rank-dependent offsets. Carrying the first twelve destinations four times reproduces the 49 recorded voicings with bass C D G A C. Ascending one semitone per edge forces at least 48 steps to raise four voices an octave. Search achieves that bound twice with different tie orders. Only the endpoints coincide.
