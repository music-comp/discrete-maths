# Independent consumer review · 29 December 2026

Sol (GPT-6.1 High), independent of Luna's source implementation, reviewed the complete mt-rs diff `13b9dbecbbfdb3a12e9c7156bab5f1d6bb5bfd86..ebcfa3d37d8c8bf7e148528771101d67af4806c1`. The consumer release/0.9.x tree was clean. The four changed paths are README.md, docs/discrete-maths-development.md, crates/mt/examples/pure_fifths.rs, and crates/mt/examples/two_routes_to_e.rs. No manifest, lockfile, CLI, library policy or schema changed. The maths API remains generic; mt-rs owns pitches, symbols, register, MIDI and cents.

## Independent reproduction

The [Rust runner](independent-consumer-review.rs) executes the actual committed examples with a command-line patch to the [fresh provider](provider-review.md), SHA-256 `45903683665bab2d6f9980df79b2c55404eac1d16a8df15f4e79f40d64b57cab`, `.cargo_vcs_info` pin `39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b`. Its [tree](consumer-provider-tree.txt) contains exactly one provider at the fresh extraction, shared by the mt-rs library and CLI. Private Cargo targets and scratch live outside all source ancestry. No shared configuration was written.

On both Rust 1.95.0 and 1.91.0, in debug and release:

- `pure_fifths` bytes match a fresh execution of the baseline source obtained directly by `git show 13b9dbec:crates/mt/examples/pure_fifths.rs`. The baseline binary is built separately with the same current public library and packaged provider, isolating the example delta. The parser also checks each physical frequency and accumulated cents from independent A4=440 formulae, plus all five lines, partial indices, shifts, exact ratios, C3/G3/D4/A4 and the A3/A4 explanation. This is stronger than the existing Project10 example fixture's field checks, whose complete code was inspected. The coordinator separately replays the extracted-package fixture.
- Actual `two_routes_to_e` stdout is parsed against independent expectations: the unreduced product 2/1; partial stacks 16,24,36,54 and 54,72,96,128; nearest MIDI arrays [48,55,62,69] and [69,74,79,84]; symbols C⟨5⟩ and A⟨4⟩; octave ratios 5/4 and 81/64; and directed 81/80 and 80/81. Independent integer checks establish each step, the shared partial 54 and three-octave span. Each E frequency is checked from `440 × 2^(−21/12) × partial/16`; nearest MIDI is independently computed, and the residual uses the E5 reference `440 × 2^(7/12)`. Display comparisons allow only six-decimal rounding, with an absolute tolerance of 0.000000501 for each printed scalar. The negative and positive signs are checked explicitly; their difference agrees with the comma within combined rounding. Source inspection confirms both new operations actually derive these results before formatting.
- Existing `periodic_harmonics` passes its two registered boundary cases with signed residuals. The preserved Project04 public study is compiled and rerun unchanged against the actual libraries, passing 8,619 signed two-step compositions, both stacks, E5 comparison and its exact reference witnesses. Its old runs are not substituted for these new runs.

The [summary](independent-consumer-result.txt) and all twenty raw transcripts in [consumer-replay/](consumer-replay/) preserve those executions. Every run passed. No implementation repair or substantive finding was needed.

## Reviewer correction and limits

The initial optional periodic-output parser incorrectly expected six frequency decimals and omitted an explicit positive sign. The actual established example prints three decimals and signed cents. That review-only assertion failed with `76.000 Hz -> 75.000 Hz, fifth period -1 (+22.930588 cents)`; the source was correct. The parser was corrected from the inspected existing example, and the complete four-run matrix was rerun successfully. This did not change product source, acceptance criteria or iteration accounting.

The reviewed staging guide points to the exact provider pin, tree and stable archive hash independently reproduced here. Its command-line patch leaves manifests and shared configuration untouched and distinguishes local adoption from later registry handoff. README links to the runnable example rather than copying its lesson. Existing CI was inspected: examples receive all-target lint, the default workspace tests do not alone run example test harnesses, and the coordinator separately checks those harnesses and coverage. Hosted OS matrices and public registry resolution were not triggered or claimed. Full package/feature/CLI/coverage matrices are coordinator-executed evidence in the [arc replay](../../artifacts/replay.md), not Sol's personal runs.

## Reproduction

Set up a temporary Cargo binary as for the provider review; add `music-comp-mt = { path = "<mt-rs>/crates/mt" }` plus a `[patch.crates-io]` entry pointing to the same extracted provider. Resolve its lockfile offline. The runner uses this client to build the baseline and original study, and runs the actual consumer examples from the source workspace with `--locked --offline` and a command-line provider patch. Compile the runner with rustc edition 2024, adapt its mt-rs and preserved-study paths if needed, and set `SOL04_REVIEW_ROOT` to the scratch root containing `client/` and `package-target/package/music-comp-discrete-maths-0.2.0/`. Its private target directories are chosen per compiler. The checks use public production definitions, actual executable output and exact committed baseline code.

S3 and S4 are independently satisfied. S5 and formal slice close require reconciliation of the complete durable coordinator matrices. The separate fresh composition reviewer remains responsible for the arc's higher-scale gate.

## Final reconciliation

The pending statements above describe this leg's evidence cutoff. All slice rows are now accepted in the [final independent verification](../cdc-verification.md); the coordinator matrix is reconciled there. The fresh higher-scale composition gate remains separate.
