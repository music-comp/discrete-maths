# Project01 · Arc04 · Ordered stacks and voicings · slice01-ordered-traversals · Ordered traversals on a circle

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [First assignment](cc-prompt.md)

Provider `b6241fabca5f9e50694f16feadda222c49e129ab` at /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x, adopter `43427eb8720aacc491efc015d650556912f4954f` at /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.8.x. Target discrete-maths. Work only on src/traversal.rs, tests/traversal.rs, src/lib.rs, README.md, NOTICE.md and the release-test command only. Use the plan and ledger of this assignment at the exact planning commit communicated by Sophie. The Arc04 authority, source branches, ownership and staging boundaries in the paired arc plans apply.

## Ordered traversal primitives

Deliver one discrete-maths patch. Add src/traversal.rs, src/lib.rs export, tests/traversal.rs, README.md and NOTICE.md. Extend the existing release-test line in .github/workflows/ci.yml with --test traversal. Keep the crate dependency-free, edition 2024, MSRV 1.91.0. No unsafe code, lint exemptions, version edits or music types. No changes to the other checkout.

### Binding contracts

The following are public in traversal. All array operations use const N: usize. Use safe fixed arrays and no heap allocation in the operations below. Reuse cyclic::{CycleError, cyclic_gaps, translate_with_carry}. Document invariants, complexity, failures and examples for callers.

1. index_permutations::<N>() returns a lazy fused iterator of [usize; N] in ascending lexicographic order. Start at 0..N, visit each permutation once and include one empty permutation. No factorial length computation. Use the rightmost rising pivot, rightmost larger successor and suffix reversal. Do not sort chord tones, filter by a music rule or special case four.
2. integrate(start: i64, steps: [i64; N]) -> Option<[i64; N]> returns destinations after each successive signed step, excluding the starting value. differences(start: i64, points: [i64; N]) -> Option<[i64; N]> reconstructs the consecutive signed changes. Empty arrays succeed, any unrepresentable result returns None. Use checked arithmetic. The two functions are inverses where defined. These also integrate deviations relative to a nominal gap and invert that operation without knowing the nominal gap.
3. walk(period: u32, start: u32, steps: [i64; N]) -> Result<[u32; N], CycleError> returns the ordered destinations after each step using canonical start and positive period. Validate period then start even when N is zero. Zero steps, signed extrema, revisits and multiple turns are valid. Reduce each destination before the next translation. Never require a one-turn sum. The existing points_from_gaps has a different domain.
4. Direction with Forward and Backward variants and neighbour_displacements(period: u32, points: [u32; N], direction: Direction) -> Result<[i64; N], CycleError> give signed motion to the strict cyclic successor or predecessor in the supplied set, preserving the input positions. Reject zero period, empty, first noncanonical coordinate in original order and then duplicates (NotIncreasing indexed in the sorted copy as for cyclic_gaps). For a singleton return plus or minus one period. This is the lift of a permutation of the residues, not numeric transposition by one. For [0,7,2,9] forward is [2,2,5,3] and backward is [-3,-5,-2,-2]. Sort a copy and use cyclic_gaps and binary searches. Domain and sign are binding. Local helper names and equivalent algorithms are at your discretion.
5. uniform_shift(before: &[i64], after: &[i64]) -> Option<i64> yields a common representable translation in corresponding positions. Return None for unequal lengths, empty input, arithmetic overflow or nonuniform motion. Equal nonempty inputs give Some(0). Do not sort, project or collapse multiplicity.

### Evidence

Read the mt sources in the manifest. Name actual historical authors and witnesses in NOTICE. These are fresh generalisations. Keep the two licences. Supply runnable README examples for both a rhythm and a free multi-turn walk. Test permutations with independent nested enumeration or selection through N=7, exhaustion, N=0 and N=1. Compare walks, signed differences, translations and inverse laws to widened integer calculations including i64 bounds. Exhaust circular neighbours on all small sets with non-sorted inputs using a one-unit search independent of production, plus odd, even, singleton, zero, duplicates, out-of-range precedence and u32::MAX. Test [7,7,7] from 0, a literal reverse, rhythm, nonuniform shifts and equal endpoints. Check debug and release without weakening existing tests. Run the provider gates on both toolchains in scratch and test an independent client of an extracted package. Record commands, counts and failures.

## Assignment history

- v1.0 · 2026-12-22. Initial assignment cc-prompt.md for the exact source pair above. CC supplies a proposed result and CDC reviews it independently.

- v1.1 · 2026-12-22. [Accepted locally](closing-report.md) at e715c3c and 43427eb after [independent review](cdc-verification.md).
