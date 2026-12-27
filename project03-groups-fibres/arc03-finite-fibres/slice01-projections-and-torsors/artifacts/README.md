# Where Is One?

[Play the quartet](where-is-one.mid) · [Read the score generator](where-is-one.rs) · [Run the catalogue check](catalogue.rs)

Follow the bassoon. It plays C3, D3, G3, A3 three times. Each note gets one bar at 80 beats per minute. The horn, clarinet and flute take turns coming in late, so one harmony hangs over the beginning of the next.

| Start | Bars | Family | Zero | Labels in successor steps |
|---|---|---|---|---|
| 0 s | 1–4 | Quintal | C in the bass | 0, 1, 2, 3 |
| 12 s | 5–8 | Quintal | D in the bass | 3, 0, 1, 2 |
| 24 s | 9–12 | Quartal | A in the bass | 1, 2, 3, 0 |

At bar 5, try to hear the difference. The MIDI markers change and every note event repeats exactly. The G-bass voicing is now one step from the origin. It was two. Travelling from D to G takes one step either way.

At bar 9, keep your ear on the flute. It starts on D4 where it played A4 before. The pitch classes still agree, even as the upper voices come closer together. Here are the four arrivals in concert pitch, once the late entries have sounded.

| Bassoon | Quintal upper voices | Quartal upper voices |
|---|---|---|
| C3 | G3 D4 A4 | G3 A3 D4 |
| D3 | A3 G4 C5 | A3 C4 G4 |
| G3 | C4 A4 D5 | C4 D4 A4 |
| A3 | D4 C5 G5 | D4 G4 C5 |

The horn keeps its line too. **The clarinet and flute exchange pitch classes** while keeping their vertical order. This is a property of these particular lifts. In mt-rs predecessor numbering the last four bars read 3, 2, 1, 0. The markers use a common successor convention throughout.

## What we measured

[The catalogue client](catalogue.rs) builds the two projections from the actual mt-rs inversion cycles. The coarser projection takes a registered representative to its pitch set. The other also retains which family was chosen. Only *common* octave translations are identified, with voice order retained. The check covers the selected families. Other spacings lie outside its scope.

For each set, the same scalar successor acts on both cycles. Its orbit from any one state has size four. It cannot take one family into the other. A choice of representative over each base point is a section. A regular group action on a nonempty fibre is extra structure. It identifies a unique group element for each ordered pair. For a left action, writing `d(x,y)` for that element gives

`d(x,z) = d(y,z) ∘ d(x,y)`.

Changing the origin from z to w replaces coordinates `d(z,x)` by `d(z,x) ∘ d(w,z)`. The independent [noncommuting check](independent.rs) tests the order of those factors using the six permutations of three objects. Rotations alone cannot expose an order reversal.

## A second action on all eight states

The [original dyad argument](../../../../artifacts/02-dyads-and-symmetry.md) explains the pitch-class pairing. [Matching the bass in register](pair.rs) sharpens that statement. Write the ascending quintal representative as `[a,b,c,d]`. Find the unique quartal representative with the same bass class and shift **the whole quartal chord** by octaves to match the exact bass. For every one of the 228 × 4 pairs the result is

`[a,b,c,d] → [a,b,d−12,c]`.

The return map on a quartal input is `[a,b,c,d] → [a,b,d,c+12]`. Direction matters. The first formula applied twice would drop the entire upper dyad an octave. C3 G3 D4 A4 becomes C3 G3 A3 D4. This is how the clarinet and flute can exchange pitch classes without crossing each other. The formulas compare two selected families. They do not grant permission to move any individual voice by an octave inside a single equivalence class.

Let U advance all four voices to the next member of their chord scale and H switch families at fixed bass. Both descend to the common-octave quotient. Since successor commutes with a shift by an octave and acts separately on each pitch, U commutes with the swap and octave adjustment in H. We have U⁴ = H² = identity on these classes. The four powers of U stay in one family and H exchanges the families. Consequently the eight operations UᵏHᵉ give eight different destinations from any starting state. This proves regularity for **C₄ × C₂** with this choice of actions.

The client derives both permutations from the actual lifts, checks both formulas, rejects the scalar-only action as nontransitive on eight states, then checks the enlarged action with the same `Torsor` constructor. It reconstructs 228 × 8 × 8 = **14,592** ordered motions. This extra operation belongs to the experiment. The API supplies no default family switch.

Why did [the earlier calculation](../../../../artifacts/02-dyads-and-symmetry.md#the-remainder-and-its-group) give D₄? That group acts by relabelling the four pitches while preserving the partition. H acts on the two upper **positions** of the current word and adjusts register. A fixed pitch relabelling and a change of position answer different questions. Eight states admit more than one regular action.

## Replay

Use a clean checkout of discrete-maths at `1e9b57e9ffb20c70e7bbccee7f160e657bbe03ff` and a clean export of mt-rs at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`. Use absolute paths and a fresh output directory per toolchain. Rust 1.91.0 and 1.101.0 each need rustfmt and Clippy. [The matrix runner](matrix.rs) invokes Cargo offline and requires cached dependencies including the published 0.1.0 used by mt-rs. An ordinary `cargo fetch --locked` in each checkout populates the respective locked dependencies. The package still declares 0.1.0. The external comparison client depends directly on the unpacked candidate, leaving mt-rs on its own registry dependency.

From this directory, with the appropriate compiler active, substitute paths for SOURCE, OUT and MT. Use a writable scratch location for the executable.

```text
rustc --edition 2024 matrix.rs -o /tmp/fibre-matrix
/tmp/fibre-matrix SOURCE OUT MT catalogue.rs
mkdir -p OUT/client/src/bin
cp independent.rs arc-probe.rs pair.rs OUT/client/src/bin/
cargo run --manifest-path OUT/client/Cargo.toml --locked --offline --bin independent
cargo run --manifest-path OUT/client/Cargo.toml --locked --offline --bin arc-probe
cargo run --manifest-path OUT/client/Cargo.toml --locked --offline --bin pair
```

The runner performs formatting, lint, debug and release tests, warning-denied documentation, package checks, archive comparisons, an unpacked build, README examples and the catalogue replay. The final pin passed 92 tests including rustdoc per profile and 23 external README tests per compiler. [The slice reviewer](independent.rs) counted 434 projections, 856 accepted sections and 216 noncommuting-group triples. [The arc reviewer](arc-probe.rs) used degree-four group elements acting on six points with permuted labels, finding 108 triples that expose reversal. The catalogue check reports 228 sets, 456 family fibres, 1,824 states, 7,296 ordered within-family motions and 29,184 changes or choices of origin. The two midpoint directions are +1 and +3 modulo four.

For the separate downstream test, use a **disposable** clean copy of MT. From its root, substitute the full path to OUT in both commands. Cargo updates only this disposable lockfile on the first command.

```text
cargo --config "patch.crates-io.music-comp-discrete-maths.path='OUT/dist/music-comp-discrete-maths-0.1.0'" tree --offline -p music-comp-mt --depth 1
cargo --config "patch.crates-io.music-comp-discrete-maths.path='OUT/dist/music-comp-discrete-maths-0.1.0'" test --offline --locked --workspace --all-features
```

The tree selected the unpacked candidate and stable passed 1,131 tests. To regenerate the study, create a separate Rust 2024 binary with [where-is-one.rs](where-is-one.rs) as `src/main.rs` and use these dependency entries, replacing OUT again.

```toml
[dependencies]
music-comp-discrete-maths = { path = "OUT/dist/music-comp-discrete-maths-0.1.0" }
midly = { version = "=0.5.3", default-features = false, features = ["std", "strict"] }
```

Run `cargo run` in that binary’s directory. The program rereads the MIDI, checks all four lines and 48 attacks, compares the three passes, and verifies every release. Both compilers produced identical bytes from the stable distribution, SHA-256 `0b7acafa40b50c32e376ca806cad5cb7b30628fbe838699e3dfa86a2cad1b4d8`. Timing, pitches and event equality are machine-checked. How the change feels remains a listening question.
