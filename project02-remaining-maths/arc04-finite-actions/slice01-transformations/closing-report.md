# Slice01 · Signed distance, finite classification and chains

[Plan](slice-plan.md) · [Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Reproduction](artifacts/README.md) · [Results](artifacts/results.md)

Accepted locally. Three public operations express the calculations common to multiple applications. Music-specific restrictions and the naming of a class stay with the caller. The paired revisions are discrete-maths 1bfa7ed4e06366917add1433532d7e6c285614d9 and mt-rs 20208ff39f0d3c8e5981d9ac38ea552891f9ca47. Both are local. The release baselines are 5be77b7b7c152044044c8aa820a12455f922ac6e and d8fb58e4e5c3e5a9a00e00102bd29ae1107118a4.

## Row walk

* DS01 passed. The shortest direction is chosen by comparing the forward distance with its complement, independently of any sign convention except at an exact tie. Sol covered 179,080 cases plus validation order. Signed output across all u32 periods fits i64.
* DS02 passed. Distinct images are indexed once per representative. First ownership, repeated labels, unknowns, stable within-class duplicates, absent classes and inconsistent observations are checked. The 14 complete musical classes recover the full catalogue and its degrees. Merging Q777 and Q767 breaks degree constancy. Q777 and Q787 remain distinct even though their degrees agree.
* DS03 passed. The trace includes its start. Typed failures retain a zero-based position and the cause. A repeated pitch in the demonstration fails on step 1. Independent checks count calls through first and late failure with non-Clone data.
* DS04 passed. Both README examples and staged clients execute. The pinned consumer uses every new operation. See the matrix in [results](artifacts/results.md).

## Decisions and bubble-up

The [review amendment](cc-prompt-iteration01.md) records a necessary assumption about class identities. Ordered images and labels are the caller's responsibility. This changed documentation before the final pin. Sol also caught a [stale guide anchor](cc-prompt-iteration02.md) pointing to an import. After correction, the replay checks all six targets in the affected files. An early independent probe assumed Display on Chord and was corrected to compare typed values. The current compiler uses separate Cargo output directories. The current-stable proof follows Cargo metadata for artifacts. Preserve the original replay for earlier toolchains.

All requested operations have a production use. No new dependency, CLI, release number or inherited attribution change. Earlier work on grouping positions remains valid. The two catalogue loops can now share a grouping strategy without moving the rules for voicings. No change of scope or additional slice arose. Retain the cohort of musical and package checks at the arc gate.
