# Arc06 retrospective · 27 December 2026

The coordinator reviewed the [search retrospective](slice01-lifted-search/cdc-retrospective.md), [example retrospective](slice02-four-returns/cdc-retrospective.md) and [fresh composition review](cdc-verification.md). See the [closing report](closing-report.md) for evidence and scope.

## The difference between a rank and a register

The [Arc05 recommendation](../arc05-cycles-and-holonomy/cdc-retrospective.md) to keep base, rank and register separate supplied the decisive test. Asking for the address of an inversion in the finite model and asking four players to reach the next octave lead to different answers. With an added common octave the finite address is unchanged. Keeping the ordered tuple in the key yields 48 moves. A six-step, two-lap triangle isolates the same distinction without any pitch conventions.

The first search happened to choose every recorded step in *Four Returns*. A regression test asserting that particular word would have confused a deterministic tie break with a musical requirement. Banning all eleven intermediate sets still allowed 8,433 shortest ascents. The [comparison study](slice01-lifted-search/artifacts/README.md) tests that freedom while the archive replay separately requires exact note-for-note agreement.

## How the checks complemented one another

The small topology test in the implementation uses endpoint parity for the swap labels. Those labels cancel around loops. Sol's independent suite gives each potential edge three choices, absent, identity or exchange. It therefore includes a triangle with exactly one exchange. Both check shortest paths, and the latter can expose errors returning to a different sheet. Keep that distinction when changing either suite.

The [second review client](slice02-four-returns/artifacts/arc-probe.rs) counts paths on ordered tuples. The coordinator enumerated all 166,320 movement orders for one lap and independently counted directed walks on pitch-class sets. The 12- and 48-step results agree. The simplification to counting base walks works because a fixed number of successive rises determines total displacement, and cyclic order is preserved. It would need fresh justification for another transport rule.

## Handoffs and reproduction

The first draft of the example used separate numbering for the family projection and computed the selected voicing IDs again in the main routine. Before the pin we aligned the two projections on a shared state set and passed the section's origin and its computed successor directly to the search. The original composition now uses the full lifted path and a register check at each step. The README example also became directly copyable from GitHub.

The Cargo checks use clean commits and external clients with their text fixtures beside the source. An optional Clippy invocation for the counting program in the generated documentation harness reported two existing standalone README main functions as needless under doctest wrapping. The actual crate's Clippy checks and all external README tests passed. The counting program passed separate warning-denied Clippy checks on both compilers in its own client. Keep README execution and optional fixture linting separate to make failures attributable.

Parallel acoustics work shared the planning branch. An isolated planning worktree preserved the planning cutoff for each handoff. Integrate against the latest shared planning history and verify the acoustics paths are unchanged. This decision is specific to concurrent writes. The local evidence warrants no comparative conclusion about model performance or the effectiveness of the workflow in general.
