# How much choice does one inversion allow?

[Original performance](../../../../artifacts/four-returns/Four-returns.mid) · [The Other Stair](../../slice01-lifted-search/artifacts/README.md) · [Counting program](count.rs) · [Independent registered calculation](arc-probe.rs)

From C3 G3 D4 A4 to D3 A3 G4 C5, the players must rise by 2, 2, 5 and 3 semitones respectively. Give one player one upward semitone at a time. Before checking chord legality there are

`12! / (2! 2! 5! 3!) = 166,320`

ways to arrange these moves. An explicit enumeration visits every ordering. At each step require distinct ordered voices and a legal four-class set as recognised by mt-rs. **30,988** routes survive. Excluding all eleven pitch-class sets inside the first lap of *Four Returns* still leaves **8,433**. The two routes in *The Other Stair* were chosen from those possibilities, the first from the full set and the second from the restricted set. They have the same harmonic endpoints and no common intermediate chord.

## Why a finite calculation can count registered ascents

For these moves, pitch classes cannot pass each other on the circle. A moving voice can only enter a vacant adjacent class. Lift the circular order to an increasing sequence of integers repeated every octave. At the end of a closed base walk the ordered voices occupy the original sequence shifted by a common number of scalar steps. Each such step increases the sum of their pitches by twelve semitones. A closed ascent of length 12k therefore has the **specific registered endpoint** obtained by k successor steps. This proof uses all four distinct classes, fixed voices, upward unit moves and the common-tone rule. The largest starting pitch plus 48 is 117, within MIDI limits throughout.

Count the directed walks without listing each one. Direct each of the 600 edges toward the move that raises a voice. Start at the opening with one way to be there. At each tick add the count at the tail of each directed edge to its head in a fresh zeroed vector. The length supplies the information that would be lost by merging registers across different ticks. Reading off the opening after each twelve steps gives these counts.

| Moves | Ordered endpoint | Ascending paths from the opening |
|---:|---|---:|
| 12 | D3 A3 G4 C5 | 30,988 |
| 24 | G3 C4 A4 D5 | 6,414,445,872 |
| 36 | A3 D4 C5 G5 | 1,303,663,202,324,896 |
| 48 | C4 G4 D5 A5 | 280,523,624,524,772,987,585 |

There are three different compositional questions even when all players finish one octave higher.

- Repeat the same base lap four times. There are 30,988 choices of lap.
- Come home every twelve moves, choosing each lap independently. There are 30,988⁴ = 922,091,862,089,748,736 sequences.
- Require only the final octave return. There are 280,523,624,524,772,987,585 sequences.

These count ordered voice moves with the stated constraints. They make no distinctions of rhythm, articulation or instrumentation and give no ranking of musical value. The [separate registered calculation](arc-probe.rs) uses a different state space, propagating counts directly on ordered pitch tuples within the endpoint bounds. It independently agrees at 12 and 48 moves. At a fixed length the base calculation is sufficient for this example. An unrestricted shortest-path search cannot generally discard register.

## Package replay

Use Rust stable 1.101.0 and Rust 1.91.0 with rustfmt, Clippy and the dependencies cached. Repeat with a fresh TMP for each compiler. SOURCE is a clean discrete-maths checkout of `9c5ac78a19640b1cc5a3d558245a2349b178c81c`. MT is a disposable export of mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`. FIRST is the [first artifact directory](../../slice01-lifted-search/artifacts/README.md), SECOND this directory and SCORE the [preserved score directory](../../../../artifacts/four-returns/README.md). Substitute absolute paths for these names and for TMP.

```text
mkdir -p TMP/fixtures
cp FIRST/search.rs FIRST/catalogue.txt FIRST/walk.txt TMP/fixtures/
cp SCORE/Four-returns.mid TMP/fixtures/
cp -R SCORE/check TMP/fixtures/
rustc --edition 2024 --cfg performance FIRST/matrix.rs -o TMP/matrix
TMP/matrix SOURCE TMP/out MT TMP/fixtures/search.rs > TMP/run.log
cd TMP/out/client
mkdir -p src/bin
cp FIRST/independent.rs FIRST/walk.txt SECOND/count.rs SECOND/arc-probe.rs src/bin/
cargo run --locked --offline --bin independent
cargo run --locked --offline --bin count
cargo run --locked --offline --bin arc-probe -- FIRST/catalogue.txt
```

The matrix checks a clean package, the three input files, a relative listening link, the example output from source and unpacked crate, the original Rust MIDI reader, every README example and the mt-rs client using the candidate as its sole maths provider. The original MIDI digest is `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0`. It has 13 attacks and corresponding releases on each of four parts. For the stable downstream rehearsal use a second disposable clean export MT2. The [helper](downstream.rs) lets Cargo revise only the exported lockfile, checks metadata, the inverse dependency tree and the single provider, and tests that workspace.

```text
rustc --edition 2024 SECOND/downstream.rs -o TMP/downstream
TMP/downstream MT2 TMP/out/dist/music-comp-discrete-maths-0.1.0
```

The candidate still declares 0.1.0. The commit and archive identify this build. No publication or registry resolution of new code is implied.
