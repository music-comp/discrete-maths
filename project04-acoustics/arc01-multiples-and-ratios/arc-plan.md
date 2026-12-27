# Arc01 · Multiples and exact ratios

[Project04](../project-plan.md) · [Composition ledger](ledger.md) · [One implementation slice](slice01-multiples-and-ratios/slice-plan.md)

Given a base of 110, request the first 16 positive multiples. Term seven is 770. Its dimensionless ratio 7/1 reduces to 7/4 in the first period, with carry 2, without discarding its register. Expose a reusable lazy iterator and positive rational reduction in `music_comp_discrete_maths::ratio`. All callers must be able to reconstruct their inputs exactly where the contract is rational. DA01 and DA02 apply here. DA07–09 get partial evidence and stay open for checkpoint replay.

## Design and intake

Existing `sequence` offers checked prefixes, and `cyclic` supports additive residue operations. Neither models multiplication by a rational period. Reuse the existing API conventions for private validated state, typed errors and examples. Use integer bounds for exact comparisons, never an approximate logarithm to decide which period contains a rational.

A single assignment delivers the two pieces needed by M1 together. The consumer must not need a logarithmic API or know the reducer’s internal representation. Ordered multiples take constant auxiliary space. A positive u32 inclusive index is exactly representable in f64. Check the last product before issuing an iterator. It bounds every earlier product. For exact reduction prefer a checked implementation over u64 components with cancellation and an explicit overflow error. A direct octave operation for positive integers is total over this index domain. Verify it against the general reducer.

## Composition

Test the published-facing API through an unpacked candidate. Compare all small rational inputs with a separate integer oracle, including asymmetric and sub-unit cases. Test both compilers in debug and release with lint, rustdoc, packaging and external README examples. Record the package identity and make it available to the sibling arc. M1 must consume those bytes. Verify actual dependency resolution and output from the two packages before closing the pair. Acoustics stays open.

## Paired preflight and authority

Duncan selected OpenAI Codex Autonomous Mode with this coordinating chat planning and reviewing at programme level, GPT-6.1 Sol High as CDC and independent reviewer, and GPT-6 Luna High as CC. The immediate scope is the first paired increment. No later arc is assumed. Source worktree bases and the final endpoint are pending Duncan’s selection. Hold implementation assignments until the pin and boundary are recorded. No release or default branch edits, pushes beyond the initial two planning commits, publication, tags or version changes.

Planning starts at `2ce1dca` in discrete-maths and `9108dac` in mt-rs, verified on GitHub. Both plans stay in their own worktrees. Project03’s parallel Arc06 plan at `local/project03-arc06` explicitly keeps `release/0.2.x` and isolates its planning changes. Keep this work inside the two designated project directories and dedicated source branches. Leave unrelated files and indexes untouched.

## Baseline rehearsal

The coordinator rebuilt `music-comp-discrete-maths` 0.1.0 from `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` with Rust 1.91.0 and stable 1.101.0. Each archive matched the checksum `762e4a6f2c096801f7adcdbe8508bfa872feeaabb2b248114611572724817986` recorded in the mt-rs lockfile. The original mt-rs 0.8.0 workspace at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` passed 1,131 tests on stable. Both rehearsals passed debug and release suites, feature checks, staged binary installation, help and packaged README tests using that unpacked provider.

Two verification corrections mattered. Count resolved packages in Cargo metadata separately from dependency declarations. Put the provider patch in a disposable parent directory’s Cargo configuration so Clippy sees the same dependency as Cargo. Only scratch lockfiles change. [Rust replay](slice01-multiples-and-ratios/artifacts/replay.rs) and [reproduction notes](slice01-multiples-and-ratios/artifacts/README.md) live in the provider plan. These results predate the feature and cannot close any delivery row.

Sol’s read-only design review at those planning pins confirmed the D1 and M1 split. Require validated reduced inputs before any third-party rational constructor, exact comparisons, checked products after cancellation, and a terminal-safe index at u32::MAX. Check 3/4 = (3/2) × 2⁻¹ and 10 = (10/9) × 3² independently. The eager musical limit is separate from the provider’s lazy index range.

## Version History

- 1.0 · 27 December 2026 · Open the first acoustics increment and name its direct harmonics consumer.
