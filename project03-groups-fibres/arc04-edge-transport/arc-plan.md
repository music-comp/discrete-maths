# Arc04 · What does a route do?

[Project](../project-plan.md) · [Composition ledger](ledger.md) · [Slice01](slice01-checked-connections/slice-plan.md)

## Capability

Two six-edge walks from C⟨5⟩ reach the same pitch set. Does the destination alone tell a player where to land? Supply a bijection between the fibres at the ends of every directed edge. Compose it along the route and lift from a selected global state. Compare the arrivals on the target fibre. Change only the edge maps and ask again.

The [single slice](slice01-checked-connections/cc-prompt.md) delivers that whole query chain over existing Graph, Projection and Permutation. The packaged musical client will test GF05 and GF06 against mt-rs 0.8.0, including 9,600 physical moves and both [Four Returns](../../artifacts/four-returns/README.md) routes. Keep integer lifts in the experiment. Do not infer a preferred connection, add cycle bases, gauge changes, holonomy subgroups, search, or alter mt-rs.

## Design and dependencies

Follow the [petgraph survey](../../artifacts/05-rust-library-survey.md) and reuse Graph’s petgraph CSR neighbours and arcs. A supplied walk can contain repeats. Even 0→1→0 on one edge is lost by an all-simple-paths search. Identical graphs can carry identity maps or a swap on one edge. Graph traversal alone cannot decide which state arrives. The new data are directed edge labels and their checked composition. No new adjacency structure or traversal algorithm. Sol’s design review confirmed directed coverage, source and target ranks, invalid joins, zero steps and the based target comparison.

## Preflight and authority

GitHub matches planning `2fc04d51ed0447dcf8abe983f05f3f7276a9ba83` and release/0.2.x `1e9b57e9ffb20c70e7bbccee7f160e657bbe03ff`. [CI](https://github.com/music-comp/discrete-maths/actions/runs/52143545244) passed on stable and 1.91.0. Planning has no push job. Preserve the untracked Finder metadata in Arc03. The release tree and the isolated remote-free clone started clean.

Duncan authorised the same OpenAI Codex Autonomous Mode through local Arc04 close, including expedited handoffs and scoped commits. This chat coordinates, plans the arc and first assignment, writes planning records and integrates an independently accepted tree. GPT-6.1 Sol High directs and reviews the slice. GPT-6 Luna High implements. A fresh GPT-6.1 Sol High context reviews the composition after slice verification. Preserve the independent verification and retrospective at both scales. No substitutions. Escalate scope, contract, dependency or cross-repository changes, unresolved gates or five iterations. No further push, tag, version change, publication or Arc05.

Use collaboration-framework 3.2.0 and rust-guidelines 2.0.0. Both canonical trees live in /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/. Isolate implementations and probes in /private/tmp/dmtransport.tAAzzX0r. All scripts and custom checks must be Rust. Apply the Arc03 recommendation to run warning-denied Clippy on both compilers before the initial handoff and use an independently computed noncommuting oracle.

## Slice disposition

[Slice close](slice01-checked-connections/closing-report.md) · [Review](slice01-checked-connections/cdc-verification.md) · [Retrospective](slice01-checked-connections/cdc-retrospective.md) · [Reproduction](slice01-checked-connections/artifacts/README.md)

## Local close

[Composition](closing-report.md) · [Independent gate](cdc-verification.md) · [Retrospective](cdc-retrospective.md). Autonomous authority ends here.

## Version History

- 1.0 · 27 December 2026 · Open after Arc03 publication to the two branches and successful CI.
- 1.1 · 27 December 2026 · Accept the reviewed slice at 9bcd2ff with complete packaged replay and the Two Doors quartet.
- 1.2 · 27 December 2026 · Close Arc04 after independent package and composition review. Both rules and all registered score rows reproduced.
