# Paired project results

[Project report](../../closing-report.md) · [Independent verification](../../cdc-verification.md) · [Study and replay](README.md)

## Release identity

| Repository | Starting release | Tested release | Pushed planning | Push CI |
|---|---|---|---|---|
| discrete-maths | 2f32bf25ec4bca03190626ffd6351d9b56ad703f | 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae | 4812e19ae5353c79809d2ba6987e9dba03a27de0 | [2/2](https://github.com/music-comp/discrete-maths/actions/runs/51995954749) |
| mt-rs | e0481968d9b093d381e169a0305c89e002a05259 | 09f777b32b39348d1e1c0659b973f0aad0865f9f | 1e20bdf1d8df3d25bf8c91c594a3acf51d110e59 | [6/6](https://github.com/music-comp/mt-rs/actions/runs/51995961338) |

The provider went first. All four remote tips were checked. The planning branches have no push workflow. The adopter’s composite action and three documentation references point to the complete provider SHA. GitHub exercised Ubuntu, Intel macOS and Windows. All results below came from fresh local exports on 26 December 2026.

## Three independent comparisons of behaviour

1. On the original and final release pairs, six CLI calls match in all 3,039 bytes. The original studies and their fixtures come from planning commit cb67fe8fc57803264ae0d397b6a5ede022ad9792. Their original and final transcripts agree exactly for the dyad graph (665 bytes), held dyads (1,085) and reading frames (474).
2. Against the immediate Arc05 control pair, the broader Arc06 client suite produced 31 identical transcripts totalling 64,367,997 bytes on each of three compilers. This control includes APIs that did not exist at project start. Four Returns and When F moves match separately. The locked Rust MIDI reader recovered all 52 attacks in Four Returns. The oboe’s second note is the sole pitch change between the two takes of When F moves.
3. The new [bridge](bridge.txt) and [transformation](equivariance.txt) witnesses give the same 804 and 229 bytes on native and extracted builds on both stable and 1.91. The six-part study uses 86 attacks, 72 beats and 480 ticks per beat. Its Rust generator parses and checks every note after encoding. A separate decoder recovered all markers, the breath between the held fifths, all seven route stages and movement totals 34, 35 and 35.

## Verification on the final sources

All three locked matrices passed on Rust 1.91.0, local stable 1.95.0 and 1.101.0. Totals overlap across feature configurations.

| Check | Passed per compiler |
|---|---:|
| Provider including doctests | 71 |
| Optimised provider integration tests | 49 |
| Adopter workspace with all features | 1,131 |
| Library with defaults | 1,035 |
| Library without defaults | 1,035 |
| MIDI only | 1,041 |
| Serde only | 1,057 |
| Both optional features | 1,063 |
| Workspace examples | 34 |
| External README and guide clients | 16 |

In a second pass, the optimised mt-rs workspace passed all 1,131 tests on both 1.91 and stable. To reproduce from the candidate matrix’s mt directory with its private patched Cargo home and target selected, run `cargo test --offline --locked --release --workspace --all-features`.

Formatting, Clippy with denied warnings, rustdoc with denied warnings and package validation passed. All 67 guide links still select the same text. Stable line coverage reached 94.23% in the provider and 95.82% in the adopter workspace including the provider. Region coverage was 94.03% and 95.62%. Inspection of eleven executables per coverage tree located nine LLVM profile mismatches in petgraph, hashbrown and foldhash, and seven in memchr. None named project code. These diagnostics belong to this run.

## Source and delivery checks

The [population](../../arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/population.md) regenerated identically, including 65 inherited paths and final counts of 20 provider and 167 adopter Rust files. Read it with the [operation review](../../arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/operations.md). No user files were taken from unrelated planning projects. The historical timing question is retained at [DM-05](../../../project01-extract-general-maths/backlog.md#dm-05--historical-rhythm-calculations).

On 1.91 and stable, temporary manifests co-packaged all three crates. The archives contained 26, 175 and 9 entries respectively. After excluding generated files, 24 provider, 173 library and 7 CLI files matched the staging inputs, including the original staging manifests. All source files were accounted for. The extracted consumer and CLI resolved the intended libraries through the private Cargo patch, confirmed by metadata and dependency trees. The CLI, ordered choices and independent checks matched native results. The provider packages independently. On an unchanged mt-rs export with a fresh empty Cargo home, `cargo package --workspace --all-features --locked` returned 101 because the crates.io index lacks music-comp-discrete-maths. No registry publication was attempted.
