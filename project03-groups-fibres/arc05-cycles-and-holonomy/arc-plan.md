# Arc05 · What survives relabelling?

[Project](../project-plan.md) · [Composition ledger](ledger.md) · [Reference](../../artifacts/04-transport-and-holonomy.md)

## Capability

A composer returns to the starting chord. Which voicings can a walk bring back, and which changes come from the numbering alone? Carry two pieces of information through the same graph. Signed edge counts measure additive displacements. Ordered walks retain the order of operations, including noncommuting ones.

1. [Slice01](slice01-cycle-basis/slice-plan.md) builds an oriented integral basis and rooted walks over the existing Graph. Close against GF07 with independently enumerated graphs and a packaged mt-rs comparison.
2. Slice02 adds based loop maps, bounded holonomy groups, local frame changes and tree trivialisation to Connection. The next handoff follows the reviewed first pin. Compose both slices against GF07–09 on all 228 vertices. Change the tree, compare at the same base using a connecting path and check a genuinely noncommuting example.

A vertex label change conjugates the local return at the start. The 373 generators of the graph's integral cycle space need not give 373 different permutations. [Four Returns](../../artifacts/four-returns/README.md) supplies an ordered walk with a signed displacement prediction. Keep the musical rule in clients. No lifted path search, new adjacency, new dependencies, release or mt-rs edits.

## Graph decision

The [survey](../../artifacts/05-rust-library-survey.md) favours petgraph. Use its iterative Bfs on the existing CSR and retain the predecessor forest. Its 0.8.3 traversal and spanning-tree operations do not supply signed integral circulation coordinates or based generator words. One triangle traversed twice would disappear modulo two. On two joined triangles, exchanging the order of the loops preserves every signed count while potentially changing the permutation. Retain the small amount of custom algebra needed for those witnesses. Avoid a dense edge-by-cycle matrix and recursion on long paths.

## Preflight and authority

Pushed planning `ac2cadce98a5bf3061635ad2c127bbaf3dfa323e` and release/0.2.x `9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065`. Verified both remote tips. [GitHub CI](https://github.com/music-comp/discrete-maths/actions/runs/52148402320) passed stable and 1.91.0 at that exact release SHA. Planning has no matching push job. Release began clean. Preserve the untracked Arc03 Finder metadata. Canonical worktrees are in /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/. The clean, remote-free clone /private/tmp/dmcycles.ZZvUqXl0/candidate has the same branch and revision.

Duncan authorised OpenAI Codex Autonomous Mode through local Arc05 acceptance, expedited handoffs and local commits. This coordinating chat plans the arc and first assignment, owns canonical records and integrates accepted pins. GPT-6.1 Sol High directs and independently reviews each slice and prepares the next prompt. GPT-6 Luna High owns implementation and its isolated index. A fresh GPT-6.1 Sol High reviewer checks the integrated composition. Preserve verdicts and retrospectives at each level. No model substitutions. Escalate contract, scope, dependency or cross-repository changes, unresolved gates or five correction iterations. No further push, tag, publication, version change or Arc06.

Apply collaboration-framework 3.2.0, rust-guidelines 2.0.0 and both AGENTS.md files. All custom programs and automation use Rust, including scratch checks. Use Rust 2024 with stable 1.101.0 and 1.91.0. Compile packaged examples through Cargo on the committed pin and check noncommuting order with independent pointwise oracles, following the [Arc04 retrospective](../arc04-edge-transport/cdc-retrospective.md).

## slice01-cycle-basis disposition

[Slice close](slice01-cycle-basis/closing-report.md) · [Review](slice01-cycle-basis/cdc-verification.md) · [Retrospective](slice01-cycle-basis/cdc-retrospective.md) · [Reproduction](slice01-cycle-basis/artifacts/README.md)

## slice02-holonomy-and-frames disposition

[Slice close](slice02-holonomy-and-frames/closing-report.md) · [Review](slice02-holonomy-and-frames/cdc-verification.md) · [Retrospective](slice02-holonomy-and-frames/cdc-retrospective.md) · [Reproduction](slice02-holonomy-and-frames/artifacts/README.md)

## Local close

[Composition](closing-report.md) · [Independent gate](cdc-verification.md) · [Retrospective](cdc-retrospective.md). Autonomous authority ends here.

## Version History

- 1.0 · 27 December 2026 · Open after successful Arc04 push and CI. Confirm two sequential slices and the graph boundary.
- 1.1 · 27 December 2026 · Accept the reviewed slice01-cycle-basis slice at 9650d59 after both package matrices and independent public clients.
- 1.2 · 27 December 2026 · Open [Slice02](slice02-holonomy-and-frames/slice-plan.md) from the reviewed first pin with the [Sol assignment](slice02-holonomy-and-frames/cc-prompt.md) reconciled against the committed basis.
- 1.3 · 27 December 2026 · Accept the reviewed slice02-holonomy-and-frames slice at b898130 after both package matrices and independent public clients.
- 1.4 · 27 December 2026 · Close both slices after separate verification of the integrated package and the two rules, trees and frame choices.
