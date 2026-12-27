# Arc02 · What counts as a step?

[Project](../project-plan.md) · [Composition ledger](ledger.md) · [Slice01](slice01-aligned-scales/slice-plan.md)

## Capability and dependencies

Move registered voices by signed degrees in a supplied collection or into an explicitly aligned second collection. Preserve order, repeats, direction and signed period crossings. A chromatic step moves every voice one semitone. A scalar step in C G D A moves its players by 2, 2, 5 and 3. An aligned change of collection can leave common tones in place or change their function. Use these distinctions to prepare the subsequent work on fibres.

One [slice](slice01-aligned-scales/cc-prompt.md) delivers the scalar map and all voice and alignment operations together. The signed degree calculation, failures and physical voice checks share one kernel. Use 0.1.0 CyclicSet and traversal conventions, without enumerating groups. Arc01 and the [two midpoint routes](../project-plan.md#two-ways-to-reach-the-same-chord) supply integration cases. Use an external Rust client against the real mt-rs 0.8.0 catalogue. No changes to mt-rs. Defer projections, connection selection, graph transport and holonomy.

## Preflight and authority

The authorised push placed planning at `765fb6093f3408719e35fff6d3800b784a3ec86c` and release/0.2.x at `0a452fe4766fbbfa397cf54ee17af9196806f51b`. [GitHub CI](https://github.com/music-comp/discrete-maths/actions/runs/52136113451) passed stable and 1.91.0 at that exact release SHA. The planning branch has no matching workflow. Both worktrees started clean.

Duncan selected the same OpenAI Codex Autonomous Mode through local Arc02 close only. The coordinating context owns the roadmap, first assignment, canonical writes and reviewed fast-forward. GPT-6.1 Sol High as CDC oversees the slice and independently reviews it. GPT-6 Luna High as CC implements and commits in the isolated clone. A fresh Sol High context independently checks arc composition to separate the final gate from slice review. No substitutions. Use expedited direct handoffs with preserved assignments, cdc-verification.md and cdc-retrospective.md at both scales. Escalate material scope or design changes, unresolved gates or the five-correction ceiling. Stop before Arc03, any further push, release, tag or version change.

Canonical planning and release-0.2.x are linked worktrees in /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/. CC owns only /private/tmp/dm02.Z3J7pUR0/candidate, a clean remote-free release/0.2.x clone at the same SHA. Verify branch and tree on transfer. Separate build targets. Use both AGENTS.md files, Rust-only helpers, collaboration-framework 3.2.0, rust-guidelines 2.0.0 and Rust 2024 on 1.91.0 and stable 1.101.0. Verify the packaged README via Cargo as learned in Arc01.

## Slice disposition

[Slice01 close](slice01-aligned-scales/closing-report.md) · [Verification](slice01-aligned-scales/cdc-verification.md) · [Retrospective](slice01-aligned-scales/cdc-retrospective.md) · [Reproduction](slice01-aligned-scales/artifacts/README.md)

## Local close

[Composition](closing-report.md) · [Independent gate](cdc-verification.md) · [Retrospective](cdc-retrospective.md). Autonomous authority ends here.

## Version History

- 1.0 · 27 December 2026 · Open the signed generalised transposition increment after both Arc01 pushes and CI.
- 1.1 · 27 December 2026 · Slice01 integrated at e1fee0f. Explicit origins and signed carries cover both arrivals. The sparse-domain oracle checks present residues directly.
- 1.2 · 27 December 2026 · Independent composition passed on both compiler lines. Close locally with all four arc checks reproduced.
