# GF11 · CC proposed result

Coordinator’s note. The final three-input submission is recorded at the end of this document. See the [verified client](composition.rs) and [independent reruns](../../cdc-verification.md).

## First submission

Candidate release/0.2.x 9c5ac78a19640b1cc5a3d558245a2349b178c81c, tree 4ea2b93ae2221a6b2ed2dc4a7741196bcdfe539c. The client is composition.rs, SHA-256 e38f44af87c21bf347ba5d4a4c212d1376219510173d53d614d813a92041889a. The two manifests in stable/ and msrv/ select the corresponding independently unpacked package by path. Each has its own Cargo.lock. The only client dependency is the public crate.

From the acceptance directory, with Z set to /private/tmp/dmaccept.xwJTKghW:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current cargo run --offline --locked --manifest-path "$Z/cc/stable/Cargo.toml" -- "$Z/coordinator/stable/dist/music-comp-discrete-maths-0.1.0/examples/four_returns"
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup cargo run --offline --locked --manifest-path "$Z/cc/msrv/Cargo.toml" -- "$Z/coordinator/msrv/dist/music-comp-discrete-maths-0.1.0/examples/four_returns"
shasum -a 256 "$Z/cc/composition.rs"
```

Both runs passed with rustc 1.101.0 (4fe83d837 2026-12-22) and 1.91.0 (f8297e351 2025-10-28). The T/I witness carries catalogue index 18 to 27, with opening orbit 12 and stabiliser 2. The two physical midpoint arrivals are [48,56,65,71] and [47,53,60,68]. The client stores common-octave representatives, so its printed midpoint values are quotient representatives. The common-tone lap shifts each family's rank by one, with holonomy order 4. The fixed-index rule gives order 1. All 373 fundamental signed sums predict the corresponding permutations, including after reframing by conjugation. Tree edges become identity.

The requested successor gives [50,57,67,72]. The ascending search returns 12 moves, attaining the displacement lower bound 2+2+5+3. The separately replayed base destinations from the first archived lap yield all 49 ordered transcript rows, bass [48,50,55,57,60] and final [60,67,74,81]. Search results do not determine the archived route. The client reads catalogue.txt and walk.txt from the supplied package directory. It leaves MIDI semantic verification to the coordinator's independent Rust reader.

The initial compile exposed the unsigned CyclicSet coordinate type, and the first runtime attempt exposed the requirement that the scale origin be a member. Both were corrected before the pinned runs. No source or planning files were changed. Sol's independent review and the coordinator's MIDI check remain outstanding. This is proposed completion only.

## Correction 1 · Integrated MIDI verification

Independent gate review identified that the first client omitted the third packaged input. The preceding result and hash describe the first iteration and remain here for history. The current composition.rs SHA-256 is 6c29c50d44d94def33adcd2d437ca42c66287527d182d42a84d58fc3807d78be. Both manifests now also pin midly 0.5.3 with std and strict features and default features disabled. The client reads Four-returns.mid and compares its timed note-ons and matching note-offs directly to the computed replay. It checks the channel, 480 ticks per quarter, 13 attacks per part, 68-quarter track length and final release. The timing model places the twelfth change at beat 16 and sustains unchanged pitches.

The same two cargo commands above passed after refreshing the lockfiles. Each printed “MIDI matches replay: 13 attacks and matched timed releases per part”. The first iteration's statement that MIDI verification was left to the coordinator is superseded by this integrated check. Independent re-review is requested.
