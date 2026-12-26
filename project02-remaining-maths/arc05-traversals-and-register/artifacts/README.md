# Independent composition review

[Review](../cdc-verification.md) · [Rust client](composition.rs) · [Slice replay](../slice01-geometry/artifacts/README.md)

The arc reviewer wrote this client against the integrated source pair. It starts from C2, G3, D4, A5 and checks both legal stack families against paths on the sorted pitch classes. A wider spacing has the same projection as the original C3, G3, D4, A4. Moving just one voice by an octave changes the representative.

The client tries all four anchor positions at five target pitches. Twelve translations fit. For the other eight it checks the exact attempted pitch and the first failing index. On each valid translation it compares both directions of the repeated motion with a direct search for the least positive distance in the chosen direction. It checks the full octave return where possible and the three-step cutoff for the high-register example.

After the [slice replay](../slice01-geometry/artifacts/README.md), use that same toolchain, the slice artifacts variable `a` and the `record` directory printed after “Evidence under”. This copies a formatted version of the independent review client into the temporary package consumer. Both staged runs on Rust 1.91 and 1.95 matched the original native result.

```bash
stage=$(sed -n 's/^Stage evidence: //p' "$record/package.log")
cp "$a/../../artifacts/composition.rs" "$stage/client/src/bin/composition.rs"
CARGO_HOME="$stage/cargo-home" CARGO_TARGET_DIR="$stage/client-target" CARGO_NET_OFFLINE=true \
    cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin composition
```
