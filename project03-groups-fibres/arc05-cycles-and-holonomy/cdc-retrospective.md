# Arc05 retrospective · 27 December 2026

The coordinator reviewed the [basis retrospective](slice01-cycle-basis/cdc-retrospective.md), [transport retrospective](slice02-holonomy-and-frames/cdc-retrospective.md) and [independent composition review](cdc-verification.md). The [closing report](closing-report.md) records acceptance.

## What the two examples taught us

At first glance, 58 nonidentity generators at the opening and 46 at the midpoint could suggest that more returns were possible at the opening. Each number describes one spanning tree. Enumerating the whole group showed that the same four returns were possible at either point. Keeping both the histogram and the actual permutations made this distinction testable.

The catalogue is a poor test for a reversed product because its rotations commute. The [four-sheet client](slice02-holonomy-and-frames/artifacts/arc-probe.rs) checks conjugation by an element of order three between unequal subgroups. The [piano and vibraphone study](slice02-holonomy-and-frames/artifacts/README.md) isolates another mistake. Cancelling opposite edge counts before composing the exchanges would put C in the bass at 27 seconds. The verified score puts D there. These are different tests with different failure modes. MIDI validation leaves the listener free to judge the effect.

## What changed during review

The [Arc04 recommendation](../arc04-edge-transport/cdc-retrospective.md) to build external Cargo clients against clean commits worked on both compilers. The [first slice](slice01-cycle-basis/cdc-verification.md) checked integer arithmetic against explicit sums. The second independent check explored a finite set of reachable pairs, avoiding any reliance on the library's choice of generators. Both clients also ran with the final packaged code.

Before the second pin the coordinator spotted a discrepancy between three vertices and two ranks in the draft README. The corrected example also makes a tree relabelling visible. A draft review client assumed any vertex could serve as root of an existing basis. The reviewer corrected that assumption, added non-root rejection and explicitly carried returns along a path before comparing groups. The coordinator's first manual replay of the earlier catalogue omitted its adjacent walk fixture. Copying the original file alongside the Rust source fixed the client. The archived paired runner includes this step. Rust 1.91 Clippy also caught an unnecessary index loop in the score. Both compiler checks passed after an iterator rewrite.

## Carry forward

For the planned path search, keep the endpoint, finite rank and actual register visible in every prediction. Four laps recover the rank an octave higher. A search that keys only by rank would silently merge distinct registered endpoints. Reuse the packaged clients and the preserved walk during project acceptance. The two independent reviews found no outstanding correctness issue. This evidence supports the present handoff and gives no comparative measure of model performance.
