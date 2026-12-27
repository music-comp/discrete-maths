# Arc01 · Multiples and exact ratios

[Project04](../project-plan.md) · [Composition ledger](ledger.md) · [One implementation slice](slice01-multiples-and-ratios/slice-plan.md)

Given a base of 110, request the first 16 positive multiples. Term seven is 770. Its dimensionless ratio 7/1 reduces to 7/4 in the first period, with carry 2, without discarding its register. Expose a reusable lazy iterator and positive rational reduction in `music_comp_discrete_maths::ratio`. All callers must be able to reconstruct their inputs exactly where the contract is rational. DA01 and DA02 apply here. DA07–09 get partial evidence and stay open for checkpoint replay.

## Design and intake

Existing `sequence` offers checked prefixes, and `cyclic` supports additive residue operations. Neither models multiplication by a rational period. Reuse the existing API conventions for private validated state, typed errors and examples. Use integer bounds for exact comparisons, never an approximate logarithm to decide which period contains a rational.

A single assignment delivers the two pieces needed by M1 together. The consumer must not need a logarithmic API or know the reducer’s internal representation. Ordered multiples take constant auxiliary space. A positive u32 inclusive index is exactly representable in f64. Check the last product before issuing an iterator. It bounds every earlier product. For exact reduction prefer a checked implementation over u64 components with cancellation and an explicit overflow error. A direct octave operation for positive integers is total over this index domain. Verify it against the general reducer.

## Composition

Test the published-facing API through an unpacked candidate. Compare all small rational inputs with a separate integer oracle, including asymmetric and sub-unit cases. Test both compilers in debug and release with lint, rustdoc, packaging and external README examples. Record the package identity and make it available to the sibling arc. M1 must consume those bytes. Verify actual dependency resolution and output from the two packages before closing the pair. Acoustics stays open.

## Paired preflight and authority

Duncan selected the published release bases for OpenAI Codex Autonomous Mode. This coordinating chat owns the arc designs, first assignments, high-level review, planning writes and acceptance decisions within scope. GPT-6.1 Sol High directs and independently verifies the work as CDC. GPT-6 Luna High implements as CC. A fresh GPT-6.1 Sol High context verifies both sides of the package handoff before arc close. Assignments are `sol_acoustics`, `luna_acoustics` and a separate `sol_pair_gate` for composition. Do not substitute models. Use the collaboration framework, Rust guidelines and both repositories’ Rust-only rules. Preserve implementation reports, independent `cdc-verification.md` and `cdc-retrospective.md` at each closing scale. Escalate material changes, model unavailability, failing gates or five unsuccessful corrections. No self-acceptance.

Authority ends after local close of both Arc01s. No subsequent arc is authorised. Only the two initial planning commits were authorised for GitHub. Local feature and planning commits are included. No later pushes, merge into a release or default branch, publication, tags or version changes.

- `discrete-maths` planning at `2ce1dca`, source `feature/acoustics` at `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` in `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/feature-acoustics`.
- `mt-rs` planning at `9108dac`, source `feature/harmonics` at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` in `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/feature-harmonics`.
- Use the existing `.worktrees/planning` in each checkout. Stage and commit only the relevant project paths. The parallel Project03 Arc06 plan integrated at `13d02b4` records its separate planning and release/0.2.x ownership. Leave that work, old untracked files and shared indexes alone. Resolve branch integration separately.
- CDC reviews the exact pinned source. Verify the actual unpacked provider in a disposable mt-rs copy with a scoped Cargo override before closing either arc. Both crates retain their published version numbers during this rehearsal. Distinguish local evidence from release readiness.

## Baseline rehearsal

The coordinator rebuilt `music-comp-discrete-maths` 0.1.0 from `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` twice using stable 1.101.0. **Correction on 27 December** — the run labelled MSRV also resolved to stable. Sol caught the toolchain override during D1 review. Neither initial run is evidence of 1.91.0 support. The exact-version reruns are recorded at close. Each initial archive matched the checksum `762e4a6f2c096801f7adcdbe8508bfa872feeaabb2b248114611572724817986` recorded in the mt-rs lockfile. The original mt-rs 0.8.0 workspace at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` passed 1,131 tests on stable. Both rehearsals passed debug and release suites, feature checks, staged binary installation, help and packaged README tests using that unpacked provider.

Two verification corrections mattered. Count resolved packages in Cargo metadata separately from dependency declarations. Put the provider patch in a disposable parent directory’s Cargo configuration so Clippy sees the same dependency as Cargo. Only scratch lockfiles change. [Rust replay](slice01-multiples-and-ratios/artifacts/replay.rs) and [reproduction notes](slice01-multiples-and-ratios/artifacts/README.md) live in the provider plan. These results predate the feature and cannot close any delivery row.

Sol’s read-only design review at those planning pins confirmed the D1 and M1 split. Require validated reduced inputs before any third-party rational constructor, exact comparisons, checked products after cancellation, and a terminal-safe index at u32::MAX. Check 3/4 = (3/2) × 2⁻¹ and 10 = (10/9) × 3² independently. The eager musical limit is separate from the provider’s lazy index range.

## Version History

- 1.0 · 27 December 2026 · Open the first acoustics increment and name its direct harmonics consumer.
- 1.1 · 27 December 2026 · Duncan selected both isolated source branches and authorised both first arcs through local close.
- 1.2 · 27 December 2026 · [Slice01 accepted](slice01-multiples-and-ratios/closing-report.md) on `a5914c3` after independent package review.
- 1.3 · 27 December 2026 · [Local paired close](closing-report.md) at `a5914c3` after independent composition.
