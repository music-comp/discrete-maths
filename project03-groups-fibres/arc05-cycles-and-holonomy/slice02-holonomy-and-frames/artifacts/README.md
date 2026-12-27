# The Hinge

[Play the MIDI](the-hinge.mid) · [Read the score](the-hinge.rs) · [Check the OTH catalogue](catalogue2.rs)

A 45-second study for piano and vibraphone. Listen to the lowest note when the opening harmony returns. Each pass has four little squares of four beats each, followed by a four-beat landing.

| Start | Rule and route | Home bass notes in order |
|---|---|---|
| 0 s | Hold common tones | C3, C3, C3, C3, C3 |
| 15 s | Same route with two voice exchanges | C3, D3, G3, G3, D3 |
| 30 s | Retrace the second pass from D3 | D3, G3, G3, D3, C3 |

At **27 seconds** the bass lands on D3. The pitches are D3 A3 G4 C5, one scalar inversion of C3 G3 D4 A4. Every edge has been traversed once each way. Where did the extra inversion come from?

## Two squares and three voicings

Start from C3 G3 D4 A4. In square A the G and A rise a semitone in turn, then return in the same order. In square B the C and D fall a semitone in turn, then return in the same order. The score checks all seven pitch sets and eight edges against mt-rs. At every corner take the seed and its next two scalar inversions. We have deliberately chosen three states here. The full catalogue experiment below uses both families of four.

Play A, B, A backwards, B backwards. In the first pass, preserve the rank on every edge. With the chosen seeds this holds three physical pitches at every move. In the second pass give one edge of A the exchange of ranks 0 and 1, and one edge of B the exchange of 1 and 2, in both directions. This is a **different transport rule**, chosen for the study. It makes the two orders distinguishable.

The ordered word A B A⁻¹ B⁻¹ is a commutator in traversal order. Its eight signed edge counts all vanish. The three-rank return permutation has images [1,2,0]. Undoing the two loops in the same order moves the voicing. The two exchanges generate all six permutations of the three ranks. With the original rule only the identity is possible. Retracing the whole passage in reverse order brings it back. The score also checks that changing labels at each corner, with a nontrivial swap at home, changes the displayed images to [2,0,1] and leaves every recovered voicing intact. At **42 seconds** the original C3 G3 D4 A4 is back.

## The actual four-state families

The [catalogue experiment](catalogue2.rs) reuses Arc04's common-tone and fixed-index connections, checked against mt-rs 0.8.0. Each of the 600 edges is tested in both directions on eight states. Each connection uses the same ranks for both trees. The first four ranks count scalar successors from the quintal seed, the next four from the quartal seed.

For any oriented fundamental walk, compute the physical displacement by summing +1 or −1 for each gained pitch class relative to the lost one. A return to the original set makes the sum divisible by twelve. One simultaneous successor step contributes twelve semitones in total. Shifting four voices together by an octave contributes 48. The displacement divided by twelve modulo four therefore predicts the permutation on each family independently of the edge-map product.

All 373 predictions, and the inverses on the reversed walks, matched on each of [two different trees](../../slice01-cycle-basis/artifacts/README.md). For each tree the common-tone returns generate exactly four permutations on the eight states. Both families rotate **together**. Independent rotation of one family alone is absent. The fixed-index rule generates just the identity. A one-lap return of *Four Returns* is a generator. Four laps return to the original finite state, one physical octave higher.

## New labels, same motions

A frame gₓ maps old local ranks at x to new ones. If an origin advances hₓ steps, labels decrease by hₓ. To read an edge from x to y in new coordinates, undo the start label, apply the old edge, then relabel the arrival.

`P′ₓᵧ = gᵧ ∘ Pₓᵧ ∘ gₓ⁻¹`

Every intermediate pair of relabellings cancels along a walk. At a closed walk only conjugation by the home frame remains. For a tree frame choose the identity at the root. On each parent-to-child tree edge choose gᵧ = gₓ ∘ Pₓᵧ⁻¹. Every tree edge now acts as identity and each remaining edge records the whole corresponding return. In the full catalogue the cyclic shifts commute. The [additional check](arc-probe.rs) uses a subgroup that changes as a set when moved to another base so that a missed conjugation cannot hide behind commutativity.

A collection of based loops generates the holonomy group because a walk can insert the tree path to the root and its inverse at each intermediate vertex. Tree steps then reduce to backtracks. What remains is an ordered product of the fundamental walks and their inverses. This argument preserves order. The integer edge vector alone cannot recover the product in the three-state study.

## Run the experiment

Use a clean discrete-maths checkout of `b89813004f74d7bc9545d4ac2ac99f9d99b31c78` (SOURCE) and an archive of mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` (MT). Use absolute paths below. TMP is an existing private scratch directory. OUT is a fresh directory per toolchain. Run from this artifact directory. The Cargo checks use cached dependencies including mt-rs's released mathematics dependency and midly 0.5.3 for the score. Both Rust 1.91.0 and stable 1.101.0 need rustfmt and Clippy.

The [matrix](matrix2.rs) checks the release source, both profiles, documentation, package contents and external README examples. It compiles [the catalogue](catalogue2.rs) with the candidate as a direct dependency. mt-rs itself retains its registry dependency for that comparison. Its [input](walk.txt) is byte-identical to the [original transcript](../../../../artifacts/four-returns/walk.txt).

```text
rustc --edition 2024 matrix2.rs -o TMP/matrix2
TMP/matrix2 SOURCE OUT MT catalogue2.rs
```

Now build a second client using two unpacked packages. Both sides resolve the same local mathematics package in this client. FIRST is the absolute path to [Slice01's artifact directory](../../slice01-cycle-basis/artifacts/README.md), SECOND is this directory. The helper creates OUT/paired, so start with that path absent. The command below expects MT to be a disposable clean export.

```text
cargo package --locked --offline --manifest-path MT/Cargo.toml --target-dir OUT/mt-build -p music-comp-mt
mkdir -p OUT/mt-dist
tar -xf OUT/mt-build/package/music-comp-mt-0.8.0.crate -C OUT/mt-dist
rustc --edition 2024 paired.rs -o TMP/paired
TMP/paired OUT/dist/music-comp-discrete-maths-0.1.0 OUT/mt-dist/music-comp-mt-0.8.0 FIRST SECOND OUT/paired
```

[The combined replay](paired.rs) runs the two catalogues, the [integral cycle oracle](../../slice01-cycle-basis/artifacts/independent.rs), the [holonomy oracle](independent.rs), the [conjugation check](arc-probe.rs) and the score against the same candidate. The holonomy oracle follows every reachable pair of vertex and permutation on small graphs. It does not assume a list of generators. The score generator checks recorded pitches, velocities, attack and release ticks for all 204 notes and the final duration. The combined runner requires byte equality with [the archived performance](the-hinge.mid), SHA-256 `519b0f3e331e70b52bdb0e83e616c1ba007f2712281d946772791b81577f39a2`.

The composer controls which three voicings belong to the small example and which edges exchange ranks. The library imposes neither selection. MIDI checks establish the events. How they sound remains a listening question.
