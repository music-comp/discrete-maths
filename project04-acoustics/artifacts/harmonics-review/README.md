# Two routes to E

**Pre-release review of harmonics and transport.** The current tools cover the accepted harmonics work. I recommend two small additions for exact intervals. This is a proposal for Duncan’s decision. Project04 remains open.

## Play the same series two ways

Set the fundamental to one sixteenth of C3 in 12-EDO at A4 = 440 Hz. From that point on, all frequencies in the study are integer multiples of that fundamental. The note names and MIDI keys describe their nearest 12-EDO pitches.

| Reading | Partials | Nearest notes | Successive ratios |
|---|---|---|---|
| Quintal tetrad C⟨5⟩ | 16, 24, 36, 54 | C3 G3 D4 A4 | 3/2, 3/2, 3/2 |
| Quartal dual A⟨4⟩ | 54, 72, 96, 128 | A4 D5 G5 C6 | 4/3, 4/3, 4/3 |

Partial 54 joins the two stacks. Each fifth paired with a fourth spans an octave, so the six ascending steps span exactly three octaves. The two orders project to the same pitch-class set. The Rust study checks the exact partial ratios separately from passing the rounded pitch classes to `OthSymbol`.

At partial 54, try continuing by one more pure fifth. The result is partial 81. Compare it with the fifth harmonic of the starting C3, partial 80.

| Partial | Hz | Octave-reduced ratio | Nearest key | Signed cents |
|---|---:|---:|---|---:|
| 80 | 654.063913 | 5/4 | E5, MIDI 76 | −13.686286 |
| 81 | 662.239712 | 81/64 | E5, MIDI 76 | +7.820003 |

Both routes reach the same piano key. Their frequencies differ by the syntonic comma, (81/64) ÷ (5/4) = 81/80, or 21.506290 cents using unrounded frequencies. Retain the ratios through the calculation and round only for display. This gives a useful test for any proposed interval API.

## Recommendation for discrete-maths

- **Expose checked multiplication and division on `ratio::PositiveRatio`.** Both should return `Result<Self, RatioError>`. Reuse the private cross-cancelling multiplication in `src/ratio.rs`. For division, exchange the right operand’s numerator and denominator before multiplying. Both components are already positive. Require a reduced result and report `RatioOverflow` when that result cannot fit. Keep reciprocal internal unless another caller needs it.
- **Keep period reduction separate.** The two E ratios illustrate the distinction. Reducing 81/64 by period 5/4 happens to divide once. Reversing the inputs removes zero periods and returns 5/4. A directed quotient must return 80/81 in the reverse direction. The current `reduce` behaviour is correct.
- **Use the existing grid and transport operations.** For aligned degrees, evaluate `PeriodicGrid::value` at the source and destination, then call `log2_ratio(destination, source)`. Convert to cents in mt-rs. Pair the two grids by explicit order and origin. The integer register and acoustic period agree in this study because the acoustic period is an octave. Arbitrary tuning labels do not establish this correspondence on their own.
- **Keep musical policy in mt-rs.** Spelling, tuning labels, OTH identity, MIDI and CLI rendering stay with the consumer. A useful adopter would be `crates/mt/examples/pure_fifths.rs`, which currently supplies the expected ratios as literals. Keep independent expected values in tests. A general rational arithmetic library and a new transport abstraction would exceed the demonstrated need.

The [Rust study](main.rs) uses public APIs for the two stacks, projections and transport. Its local `u128` arithmetic is an independent reference for the proposed methods. It checks cancellation when dividing a ratio near the `u64` limit by itself, and genuine overflow at the 41st pure fifth. No new public methods have been implemented. If adopted, compare the new methods to this reference, including both quotient directions, before repackaging and rerunning consumer checks.

## Reproduction

| Component | Revision |
|---|---|
| discrete-maths `release/0.2.x` | `c42280073df9a77cc24447f97833bc7ef2f5597d` |
| mt-rs `release/0.9.x` | `13b9dbecbbfdb3a12e9c7156bab5f1d6bb5bfd86` |

Rust 1.95.0 packaged the clean maths checkout. The local archive SHA-256 was `fe5e50162b0d2ec97e76d63a7f8399fb46c52172b3b9551582bb7d8a8efc1b05`. On both Rust 1.91.0 and 1.95.0, locked all-feature tests including doctests passed for discrete-maths (153) and the mt-rs workspace (1,183). mt-rs resolved a single extracted 0.2.0 package. Both compilers produced the same study output. The consumer manifests still declare 0.8.0. These are local results with a temporary Cargo override. Registry resolution and hosted release CI remain separate checks.

For a fresh replay, start in this artifact directory. Use the two revisions above in separate clean source worktrees. Adapt the first two paths if necessary. Cargo needs cached dependencies for offline use.

```sh
maths="$HOME/lab/music-comp/discrete-maths/.worktrees/release-0.2.x"
music="$HOME/lab/music-comp/mt-rs"
work=$(mktemp -d)
cargo +1.95.0 package --locked --offline --manifest-path "$maths/Cargo.toml" --target-dir "$work/target"
cargo +1.95.0 new --bin --vcs none --edition 2024 "$work/harmonic-review"
cp main.rs "$work/harmonic-review/src/main.rs"
cd "$work/harmonic-review"
```

In the new Cargo.toml use these dependencies, substituting the absolute paths corresponding to the variables above. Cargo does not expand shell variables in TOML.

```toml
[dependencies]
music-comp-mt = { path = "<music>/crates/mt" }
music-comp-discrete-maths = "0.2.0"

[patch.crates-io]
music-comp-discrete-maths = { path = "<work>/target/package/music-comp-discrete-maths-0.2.0" }
```

```sh
cargo +1.95.0 tree --offline -i music-comp-discrete-maths
cargo +1.95.0 run --offline --locked
cargo +1.91.0 run --offline --locked
```

Expect one provider in the tree, the two symbols and E5 results above, 8,619 compositions and the exact arithmetic checks. For each of three octave grids (two, four and seven degrees), the study varies the starting index from −8 through 8 and both moves from −6 through 6. It checks the integer destination and the identity d(i,s+t) = d(i,s) + d(i+s,t) within 10⁻⁹ cents. This is a finite test over the specified inputs.
