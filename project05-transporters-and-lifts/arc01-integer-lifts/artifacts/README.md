# One Floor Higher

[Play the duet](One-Floor-Higher.mid) · [Musical realisation](duet.rs) · [Replay Four Returns](main.rs) · [Arc01](../arc-plan.md)

**Bassoon and clarinet, 18 seconds.** Listen for the change of mind at the halfway point. The players first go round the triangle once, turn around and find their opening fifth again. The second time they keep going. They finish on the very same fifth, an octave higher.

| Phrase | Bassoon, sounding | Clarinet, sounding | Direction |
|---|---|---|---|
| Bars 1–4 | C3 D3 F3 G3 F3 D3 | G3 A3 B3 C4 B3 A3 | Out and back |
| Bars 5–8 | C3 D3 F3 G3 A3 B3 | G3 A3 B3 C4 D4 F4 | Twice forward |
| Bars 9–10 | C4 | G4 | Let the fifth ring |

The two routes both start by exchanging the players’ roles. At that first return the clarinet plays the bassoon’s original C one octave up. The bassoon now has the clarinet’s G. Reverse the swap and the clarinet gives back the octave. Repeat the swap and the bassoon gets an octave too.

The triangle carries two local ranks per vertex. In MIDI note numbers the three pairs of representatives are (48,55), (50,57), (53,59). Two edges keep the ranks and the closing edge swaps them with offsets [0,1]. Add twelve times the traced integer to the representative for each global state. The score staggers some attacks by an eighth note to let one player lead and the other answer. The traces determine the ordered notes. Pacing, articulation and instrumentation are compositional choices.

The format 1 file uses ten bars of 6/8 at 100 quarter notes per minute. Assign bassoon and clarinet to channels 1 and 2 if the player ignores General MIDI programs 70 and 71 (zero-based). The Rust client reads the file back to check the notes, timing, channels and releases. This miniature belongs to planning. The crate has no MIDI dependency.

## Four Returns as a test

[Original score and MIDI](../../../artifacts/four-returns/README.md) · [Earlier arithmetic](../../../artifacts/check-musical-transport.rs) · [Baseline console transcript](performance.txt)

The other half of the client takes just the packaged seeds and the recorded walk. It expands the two families in each of 228 fibres. The global ID is `228 × rank + vertex`. For each directed edge it moves one voice one semitone, matches the arrival to a unique representative in the same family, and uses the common difference in octaves as the offset. It checks all 9,600 directed voicing transitions and their inverses, including 290 of the 1,200 directed edges where a single edge-wide displacement would lose information with these seeds.

Take the first twelve arrivals from the score, walk that loop four times and reconstruct physical pitches along the trace. Compare all 49 scored voicings at the opening rank. Check every other start by direct semitone movement. All eight ranks end one octave higher. Reversing the entire path retraces every pair of state and coordinate. The empty path gives exactly the same finite permutation and zero displacement.

These tests exercise a given route. Selection of a registered path and comparison across coordinate systems belong to Arc03. The [slice replay](../slice01-integer-lifts/artifacts/README.md) builds this client against a fresh package.

## Check from the score alone

The fresh reviewer’s [route check](route.rs) uses the difference of successive pitch-class sets to identify the moving voice on each of the twelve edges. It checks three starting registers for each rank and repeats the cycle four times, giving [1,152 physical movements](route.log). The reviewer ran it on the stable archive. The coordinator formatted the retained Rust source and replayed it on the 1.91.0 distribution.

After the [matrix](../slice01-integer-lifts/artifacts/README.md) finishes, run these commands from this folder against either generated client. Set `RUN` to the absolute path of the corresponding stable or msrv output folder.

```sh
mkdir -p "$RUN/client/src/bin"
cp route.rs "$RUN/client/src/bin/route.rs"
cargo run --offline --locked --manifest-path "$RUN/client/Cargo.toml" --bin route -- "$RUN/dist/music-comp-discrete-maths-0.1.0/examples/four_returns"
```
