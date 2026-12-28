# Verify registered returns

[Assignment](../cc-prompt.md) · [Slice review](../cdc-verification.md) · [Listening guide](../../artifacts/README.md)

The coordinator ran the complete local matrix on a clean `release/0.2.x` at `5b3152b6b2e8106d32ba92b1be94a692fd15cd41`, tree `796a6f4c5c4c437537346570e693586a15bb00eb`. The package version remains 0.1.0. Both archives contain 47 files. The unpacked trees are identical excluding build outputs.

| Rust | Source, docs, archive | Arc02 replay | Arc03 replay | Archive SHA-256 |
|---|---|---|---|---|
| 1.101.0 | [Stable](stable.log) | [Transporters](stable-2.log) | [Returns](stable-replay.log) | `55ee0863a922643c22cc654f3f49602b6953e2e52cf326155b79664c986d58b0` |
| 1.91.0 | [Minimum](msrv.log) | [Transporters](msrv-2.log) | [Returns](msrv-replay.log) | `9e84cd0f8061eb238cc0c799d424981c88cb386cac5dadc9690aa34c3cee3d5e` |

On each compiler, formatting, Clippy denying warnings, locked debug and release with all features (95 tests and 34 rustdoc examples per profile), docs denying warnings, package listing and verification passed. All 30 README examples ran against each unpacked crate. CI already lists the affected integration targets. The original Four Returns example agreed with the 563-byte reference on source and unpacked copies. Both earlier MIDI studies reproduced byte for byte. Git comparison with `a17134e` showed no changes to example inputs, manifest, lock, licence or attribution.

The Arc03 driver ran the 9 integer, 7 search and 5 transport tests from each archive in both profiles. [Sol’s oracle](oracle.rs) checked 36,450 algebra and coordinate cases and 4,950 independent shortest-distance queries. The first [1.91.0 client build](msrv-inference.log) stopped at E0282 in two fixture closures. Planning revision `3875abc` specified i64 parameters. Both full Arc03 replays then passed on both compilers. No supplier code changed for this repair.

[registered.rs](registered.rs) adapts [Arc01’s construction](../../../arc01-integer-lifts/artifacts/main.rs) and reads only packaged score inputs. It checks all 9,600 directed voicings, the rank-dependent edge from {0,1,4,7} to {0,1,4,8}, the registered midpoint, coordinate changes, all 373 fundamental loops, finite witnesses, actual registered search and both tie orders. [performance.rs](performance.rs) renders and parses the selected routes. Both profiles on both compilers produced the retained files. The alternative MIDI has SHA-256 `d54315adf8638bc82a268767a173e59890a384ada9c73926d7ba7d96c2fbc757` and the reference has `31eb743101102255d55a806fd6a49284ea70fafa1c200f8e6ed7eef7e7c6f08a`.

## Reproduction

Run in this folder. Set `SOURCE` to an absolute clean source checkout at the pin and `OUT` to an absolute empty scratch directory. Use both Rust toolchains with rustfmt and Clippy, tar and cached dependencies including midly 0.5.3. The first driver creates an external client, the second adds the finite-action checks, and the [third](replay.rs) runs the assembled registered examples.

```sh
PROJECT="$(cd ../../.. && pwd)"
ONE="$PROJECT/arc01-integer-lifts"
TWO="$PROJECT/arc02-transporters/slice01-transporters/artifacts"
rustc --edition 2024 "$ONE/slice01-integer-lifts/artifacts/matrix.rs" -o "$OUT/matrix"
rustc --edition 2024 "$TWO/replay.rs" -o "$OUT/replay2"
rustc --edition 2024 replay.rs -o "$OUT/replay3"
env RUSTUP_TOOLCHAIN=1.101.0 "$OUT/matrix" "$SOURCE" "$OUT/stable" "$ONE/artifacts"
env RUSTUP_TOOLCHAIN=1.101.0 "$OUT/replay2" "$OUT/stable" "$TWO"
env RUSTUP_TOOLCHAIN=1.101.0 "$OUT/replay3" "$OUT/stable" "$PWD"
env RUSTUP_TOOLCHAIN=1.91.0 "$OUT/matrix" "$SOURCE" "$OUT/msrv" "$ONE/artifacts"
env RUSTUP_TOOLCHAIN=1.91.0 "$OUT/replay2" "$OUT/msrv" "$TWO"
env RUSTUP_TOOLCHAIN=1.91.0 "$OUT/replay3" "$OUT/msrv" "$PWD"
cmp "$OUT/stable/Forty-Eight-Steps.mid" ../../artifacts/Forty-Eight-Steps.mid
cmp "$OUT/msrv/Forty-Eight-Steps.mid" ../../artifacts/Forty-Eight-Steps.mid
cmp "$OUT/stable/Forty-Eight-Steps.reference.mid" ../../artifacts/Forty-Eight-Steps.reference.mid
cmp "$OUT/msrv/Forty-Eight-Steps.reference.mid" ../../artifacts/Forty-Eight-Steps.reference.mid
```

The [downstream driver](../../../../project03-groups-fibres/arc06-lifted-search/slice02-four-returns/artifacts/downstream.rs) checked a disposable export of mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` against the single unpacked stable provider. All 1,131 workspace tests passed across 11 suites, zero ignored. This is a compatibility check on the current manifest. Repeat after integration and version changes.
