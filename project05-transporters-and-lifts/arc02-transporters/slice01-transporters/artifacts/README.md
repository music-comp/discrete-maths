# Slice01 · Reproduce the complete action

[Assignment](../cc-prompt.md) · [Independent review](../cdc-verification.md) · [Musical score](../../artifacts/README.md)

The coordinator checked `a17134e00fb9541e9b764e50a967cb34a250bb87`, tree `6c96922c4f21c062db694387c1f8660ec99bb946`. The clean release worktree stayed at that pin. Both compiler builds used offline caches, external targets and a 47-file package. Both unpacked payloads matched, excluding generated target directories. Cargo packages still declare 0.1.0.

| Compiler | Source and client | Transporter replay | Local archive SHA-256 |
|---|---|---|---|
| 1.101.0 | [Stable](stable.log) | [Stable replay](stable-replay.log) | `eb5725e3fdb75acc84ee4111fc115b1f51358ff2836264b9b332c05a7aa6d62c` |
| 1.91.0 | [Floor](msrv.log) | [Floor replay](msrv-replay.log) | `ab0c922b41713f2f2c77969f013e91511fe8e711656f6b404b97e1963674745e` |

Each compiler passed fmt, locked warning-denied Clippy, locked debug and release (90 tests plus 33 rustdoc examples per profile), docs denying warnings, package listing and verification, six integer-lift tests against the package and 29 external README examples. The unchanged Four Returns example matched its original 563-byte stdout on both source and distribution. The Arc01 client replayed 9,600 transitions, 49 scored voicings and the eight-rank return. The follow-up driver ran the six packaged group tests and both new clients in each profile. All four reproductions matched the retained MIDI, SHA-256 `81b87d49e8f45ecbbe83f5ac89b3e8b828ea45c4736afad4aea84204e28e217d`.

## Rerun

Use a clean checkout of the pin and installed Rust 1.101.0 and 1.91.0 with rustfmt and Clippy. Have tar, cached locked dependencies and midly 0.5.3 available. Start in this folder with `SOURCE` the absolute release checkout path and `OUT` an existing empty scratch directory. The [Arc01 matrix](../../../arc01-integer-lifts/slice01-integer-lifts/artifacts/matrix.rs) creates each package and external client. [replay.rs](replay.rs) then adds standalone probes to the scratch client.

```sh
FIRST="$(cd ../../../arc01-integer-lifts && pwd)"
rustc --edition 2024 "$FIRST/slice01-integer-lifts/artifacts/matrix.rs" -o "$OUT/matrix"
rustc --edition 2024 replay.rs -o "$OUT/replay"
env RUSTUP_TOOLCHAIN=1.101.0 "$OUT/matrix" "$SOURCE" "$OUT/stable" "$FIRST/artifacts"
env RUSTUP_TOOLCHAIN=1.101.0 "$OUT/replay" "$OUT/stable" "$PWD"
env RUSTUP_TOOLCHAIN=1.91.0 "$OUT/matrix" "$SOURCE" "$OUT/msrv" "$FIRST/artifacts"
env RUSTUP_TOOLCHAIN=1.91.0 "$OUT/replay" "$OUT/msrv" "$PWD"
cmp "$OUT/stable/Eight-Ways-Across.mid" ../../artifacts/Eight-Ways-Across.mid
cmp "$OUT/msrv/Eight-Ways-Across.mid" ../../artifacts/Eight-Ways-Across.mid
```

[Sol’s reference client](oracle.rs) independently builds small labelled actions and verifies product order and errors. [eight.rs](eight.rs) constructs T/I from two reflections, derives its 228 inputs from the packaged catalogue and compares ordered answers with direct arithmetic. It names a partition by the partner of slot zero. The [score](score.rs) sequences only the checked answers. Musical choices and MIDI dependencies remain here.

The [downstream driver](../../../../project03-groups-fibres/arc06-lifted-search/slice02-four-returns/artifacts/downstream.rs) tested a disposable export of mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`, using a Cargo patch to the unpacked stable package. The single-provider check and all 1,131 workspace tests passed, with no ignored tests. No live mt-rs change. Recheck at the actual version and combined source pin.
