# Independent provider review · 29 December 2026

Sol (GPT-6.1 High), independent of Luna's implementation, reviewed provider `39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b` against `c42280073df9a77cc24447f97833bc7ef2f5597d`. The release/0.2.x source tree was clean. The complete two-file diff is `src/ratio.rs` and `tests/ratios.rs`; existing `reduce` calls now use the exposed cross-cancelling method without a changed algorithm. No reciprocal, arithmetic trait, dependency or musical policy was added to the provider. CI still names both supported compilers and includes ratio tests in its optimized suite.

## Independently executed

Built a fresh archive with `cargo +1.95.0 package --locked --offline` and private `CARGO_TARGET_DIR=/private/tmp/sol04-review.sVHmQ6/package-target`. Cargo verified the extraction. SHA-256: `45903683665bab2d6f9980df79b2c55404eac1d16a8df15f4e79f40d64b57cab`. The extracted `.cargo_vcs_info.json` records exactly the reviewed SHA and no dirty flag. The independent client used a direct path dependency on that extracted package, not the source checkout.

The preserved [Rust client](independent-ratio-review.rs) forms full `u128` numerator and denominator products first, computes their GCD, reduces and then attempts narrowing. Its algorithm is deliberately different from the implementation's `u64` cross-cancellation. It compares exact returned components and `RatioOverflow`, covering both quotient directions. The [result](independent-ratio-result.txt) reproduces on Rust 1.95.0 and 1.91.0: 1,125 distinct positive ratios; 1,265,625 ordered pairs plus 50,000 deterministic wide pairs; 1,944,411 fitting operation results and 2,002,464 true overflow results. All agree. This is finite test evidence, not exhaustive enumeration of u64 inputs.

Explicit witnesses include nontrivial cross factors, overflow of naive products with a fitting reduced result, identity/inverse near u64::MAX, numerator/denominator overflow, exactly forty successful fifths and rejection of the forty-first, fourth times fifth equals an unreduced octave 2/1, directed 81/80 and 80/81, preserved values over an octave, and reverse reduction giving zero removed periods where reverse division gives 80/81.

The packaged Rust 1.91.0 `cargo test --offline --locked --test ratios` passes 7/7, including existing integer-octave and general-period reconstruction/error regressions. The two new rustdoc methods state lowest terms/cancellation, overflow and explicit period reduction, with runnable Result-propagating examples. No blocking or nonblocking substantive finding arose.

## Reproduction

Create a temporary Cargo binary using edition 2024 and put `independent-ratio-review.rs` in `src/main.rs`. Set `music-comp-discrete-maths = { path = "<fresh extracted provider>" }` in `[dependencies]`. Run `cargo +1.95.0 run --offline --release` and `cargo +1.91.0 run --offline --locked --release` with private target directories. `SOL04_RESULT` optionally names the summary output file. The archive must record the source pin above. The extracted Cargo.toml and dependencies come from the actual Cargo package.

## Remaining slice evidence

Provider S1 and S2 are independently satisfied. S3–S5 and slice/arc acceptance remain pending the actual consumer candidate, its independent musical/compatibility checks, attributed coordinator matrices and the separate arc composition gate. The coordinator has separately reported the provider matrix; that report will be reconciled against its durable replay record rather than relabelled as Sol's execution.

## Final reconciliation

The pending statements above describe this leg's evidence cutoff. All slice rows are now accepted in the [final independent verification](../cdc-verification.md); the coordinator matrix is reconciled there. The fresh higher-scale composition gate remains separate.
