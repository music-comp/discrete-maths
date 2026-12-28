# D2 implementation proposal

Source commit `a9aa43126ba695fe7c2289e331c64f2a5840ec24`, tree `f706cf7a7ba8cec8add260b3ec794960b10f74a1`, parent `a5abb6477eceb0dcd3d783e467027eeee4c62a63`. Only the assigned module, library export, tests, README and CI release selection changed. Local candidate only.

## Proposed slice dispositions

- S1 · Proposed satisfied. Signed distances use a close-value log1p path and normalized binary significands for wide ratios. Tests cover identity, antisymmetry, composition, common scaling, adjacent subnormals and maximum values.
- S2 · Proposed satisfied. Signed i32 indices retain register. Tests cover 12 and 31 divisions, period 3, seams, exact whole periods, wide anchors and extreme indices.
- S3 · Proposed satisfied. Exact u128 significand products decide represented geometric boundaries, with lower on equality. Tests cover 145, scaled 1/4 ties and adjacent floats, and bounded independent enumeration.
- S4 · Proposed satisfied within documented limits. Typed errors cover invalid inputs, out-of-range indices, unrepresentable values and coincident levels. Search permits five candidate corrections. An exact hit does not require representable neighbours, but coincident represented neighbours cause an unresolved-level error. A decision requiring an unrepresentable neighbour returns an error. Non-binary powers remain subject to float rounding.
- S5 · Proposed satisfied for implementer checks. Public rustdoc and README examples added, release CI includes the new test. Stable and 1.91.0 passed formatting, warning-denied Clippy and docs, and locked debug/release all-feature suites. Stable `cargo package --locked --list` and `cargo package --locked` passed. Independent extracted-client replay and acceptance remain with sol02.

## Commands

Using `CARGO_NET_OFFLINE=true`, explicit `RUSTUP_HOME` and `RUSTUP_TOOLCHAIN` for stable and 1.91.0:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets --all-features -- -D warnings`
- `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features`
- `cargo test --locked --all-features`
- `cargo test --locked --release --all-features`
- `cargo package --locked --list` and `cargo package --locked` on stable

## Open items

Independent package replay, cross-project adoption and slice acceptance remain pending. No dependency, version, remote or planning changes were made. No M2 work was started.

## Local decision · 28 December 2026

S1–S5 accepted at `a9aa431` following [independent review](cdc-verification.md). See [retrospective](cdc-retrospective.md). The [coordinator client](artifacts/d-proof.rs) reproduced 945 exact boundary decisions, 12,005 exhaustive nearest searches, 2,046 adjacent-float intervals and extreme ratios on both public packages. The [independent client](artifacts/d-probe.rs) uses a different full-width product witness. Use either file as the provider probe in the [Arc01 replay guide](../../arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/README.md). Stable line coverage measured 93.46% overall and 92.09% for the new module. The selected stable archive has SHA-256 `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`. Both toolchains produced identical extracted trees. No new dependency. Unresolved spacing and unrepresentable neighbours remain explicit errors. Composition with M2 is required before arc close.
