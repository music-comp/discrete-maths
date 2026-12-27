# The Other Stair

[Play the study](music/the-other-stair.mid) · [Score in Rust](music/src/main.rs) · [Hear Four Returns](../../../../artifacts/four-returns/Four-returns.mid)

In the first ten seconds a quartet climbs from C3 G3 D4 A4 to D3 A3 G4 C5. The first route is the one in Duncan McGreggor and Sofie’s *Four Returns*. Ask the quartet to reach the **same** voicing without visiting **any** of the eleven intervening harmonies. The [search client](search.rs) forbids those pitch-class sets and finds a second twelve-move ascent. Even with that extra restriction the lower bound of 2 + 2 + 5 + 3 semitones is attained.

The new study uses both paths. It changes the timing and dynamics and keeps common tones sounding. The instruments retain their positions in the tuple throughout.

| Time | Base path | Landing |
|---|---|---|
| 0–10 s | First path up | D3 A3 G4 C5 |
| 10–20 s | Second path up from the next inversion | G3 C4 A4 D5 |
| 20–30 s | First path down | D3 A3 G4 C5 |
| 30–40 s | Second path down | C3 G3 D4 A4 |
| 40–42.5 s | Hold, releasing from the top down | Silence |

The ascending orders from the opening, numbering players from bassoon to flute, are `4234 3331 4231` and `2334 3312 4314`. In the performance the second route starts on D, so the physical assignments rotate. As in the common-tone experiment both loops have the same one-step action. Their commutator closes in register. Compare [The Hinge](../../../arc05-cycles-and-holonomy/slice02-holonomy-and-frames/artifacts/README.md), whose deliberately different rule makes order audible in the final pitches. These examples concern specified transports.

The MIDI has four instrumental parts and a tempo track. The Rust writer decodes its result to check channel, pitch, attacks, release pairing, tick times and silence. The respective attack counts are 15, 11, 15 and 11. The original score and MIDI remain unchanged.

## Reproduce the checks

Use absolute paths for the placeholders. SOURCE is a clean checkout of `6dc7766076ff6163e7202d4c8d27982e9f541510`. MT is a clean disposable export of mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`. FIRST is this directory. TMP is empty. Run from FIRST once for stable 1.101.0 and once on Rust 1.91.0 with separate scratch space and cached Cargo dependencies. Include rustfmt and Clippy.

```text
rustc --edition 2024 matrix.rs -o TMP/matrix
TMP/matrix SOURCE TMP/out MT FIRST/search.rs > TMP/run.log
mkdir -p TMP/out/client/src/bin
cp independent.rs TMP/out/client/src/bin/independent.rs
cargo run --manifest-path TMP/out/client/Cargo.toml --locked --offline --bin independent
cd TMP
cargo run --manifest-path FIRST/music/Cargo.toml --target-dir TMP/music-target --offline --locked -- TMP/run.log
cmp the-other-stair.mid FIRST/music/the-other-stair.mid
```

The [matrix](matrix.rs) checks both profiles, docs, package contents and the unpacked library. Its public client patches the mt-rs dependency to that same unpacked library and asserts a single provider in Cargo.lock. [The independent search oracle](independent.rs) instead constructs explicit labelled adjacencies and enumerates finite and registered reference paths. The [catalogue client](search.rs) extends [Arc05's client](../../../arc05-cycles-and-holonomy/slice02-holonomy-and-frames/artifacts/catalogue2.rs). It verifies all entries of [the supplied data](catalogue.txt) against mt-rs, including ordered pitch classes and the two registered seeds. [The exporter](export.rs) uses only music-comp-mt 0.8.0. Run it as a bin in the same client to regenerate the 228 rows.

The primary search admits exactly those unit rises inside the coordinate box from the opening to the target. That box cannot exclude a shortest ascent. The 10,000-state ceiling includes both endpoints and counts discovered pairs. No search uses the recorded path as a tie breaker. The two ordinary queries in this run reproduce [the transcript](walk.txt) at 12 and 48 moves. Their contract allows any shortest witness. A separate comparison checks each step of the exact recorded composition.
