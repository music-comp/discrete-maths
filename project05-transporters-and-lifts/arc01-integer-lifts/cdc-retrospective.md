# Arc01 · CDC retrospective

28 December 2026 · Coordinator synthesis of Sol’s [slice review](slice01-integer-lifts/cdc-verification.md) and [retrospective](slice01-integer-lifts/cdc-retrospective.md), Luna’s [implementation return](slice01-integer-lifts/closing-report.md) and the [independent composition check](cdc-verification.md). Scope is the issued assignment at `89bcec2` through local integration of `6c1e5e8`. This record concerns the method. The independent reviewer decides the arc.

## Did the music survive?

An outside caller recovered all 49 scored tuples and the return one octave higher. The case where an empty walk and the performed walk give identical finite maps is particularly useful for future review. Checking only the permutation would have let the entire new capability disappear. The two-player study isolates the same distinction with fewer moving parts.

## Where the plan helped

Agreeing on rank and state indexing before coding let the implementation, wider-arithmetic reference and external score client proceed separately. The tiny example makes inverse indexing easy to inspect. It cannot catch all mistakes in composition order since the only permutations on two ranks commute. The degree-three tests and direct physical playback fill different gaps. The early review also tightened invalid-start error parity and the exact +1 boundary example before the candidate was cut.

The two compiler archives differed in their compressed bytes. Inspecting their contents against the same committed source settled the provenance question. Keep compiler-specific checksums and the tree ID with the handoff.

## Follow-through

- **Coordinator and CDC, Arc02 planning.** Give the consumer a pair with several distinct witnesses that induce the same point map. Check element identities as well as counts. A result that silently collapses witnesses should fail that example.
- **CDC, Arc03 planning.** Carry the opposing overflow examples into the search tests. Exercise a viable selected state when a different rank overflows and a failing actual trace when the net map fits. Observe whether the same step rule drives replay and search.
- **Project review.** Rerun the external musical client on the eventual integrated tree. These bounded tests establish the checked examples and the reviewed code path. A single slice provides little evidence about whether the workflow scales. No framework change is proposed.
