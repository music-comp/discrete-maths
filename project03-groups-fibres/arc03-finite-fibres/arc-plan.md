# Arc03 · What lives above a chord?

[Project](../project-plan.md) · [Composition ledger](ledger.md) · [Slice01](slice01-projections-and-torsors/slice-plan.md)

## Capability

Forget the spacing of a chord and the family it belongs to. Which states could have produced that pitch set? Now keep the family. Can we name the unique scalar movement from one state to another without committing to a preferred inversion?

The sole [implementation slice](slice01-projections-and-torsors/cc-prompt.md) delivers checked finite projections, inverse images, sections and a torsor on a selected fibre, plus tests and runnable public documentation. They form one query chain from global state IDs to a relative group element and back. Reuse Arc01 FiniteAction to validate the algebra and Arc02 PeriodicScale to supply the musical states. A separate packaged client checks GF04 against both families for all 228 chords. Keep the finite projection general. The client chooses which musical equivalences to preserve. No mt-rs changes, graph transport, holonomy or gauge API in this arc.

## Preflight and authority

The authorised push advanced planning to `a5b4f716b723da328167a9feb3597bad70077b19` and release/0.2.x to `e1fee0fc3559f1e62af88a8842e66174b1624f3b`. Both remote references matched. [GitHub CI](https://github.com/music-comp/discrete-maths/actions/runs/52140812200) passed on stable and 1.91.0 for that release SHA. Planning has no matching workflow.

Duncan authorised OpenAI Codex Autonomous Mode through local Arc03 close only, including expedited handoffs and commits. Coordinating chat owns programme direction, first assignment, planning writes and canonical integration. GPT-6.1 Sol High directs and independently reviews the slice. GPT-6 Luna High implements in isolation. A fresh GPT-6.1 Sol High context independently checks the integrated arc, separate from slice acceptance. No substitutions. Keep cdc-verification.md and cdc-retrospective.md at both scales. Escalate contract or scope changes, unresolved gates or five correction iterations. Stop before further pushes, tags, publication, version changes or Arc04.

The planning and release-0.2.x worktrees under /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/ started clean. CC owns only the clean remote-free clone /private/tmp/dmfibre.GFPMJ7kQ/candidate at the release SHA and branch above. Verify exact tree and ancestry before local fast-forward. Use private build targets and Rust-only checks under AGENTS.md in both trees. Apply collaboration-framework 3.2.0 and rust-guidelines 2.0.0. Rust 2024 on 1.91.0 and stable 1.101.0. Keep Cargo responsible for external client dependency discovery as learned in Arc02.

## Slice disposition

[Slice close](slice01-projections-and-torsors/closing-report.md) · [Review](slice01-projections-and-torsors/cdc-verification.md) · [Retrospective](slice01-projections-and-torsors/cdc-retrospective.md) · [Reproduction](slice01-projections-and-torsors/artifacts/README.md)

## Local close

[Composition](closing-report.md) · [Independent gate](cdc-verification.md) · [Retrospective](cdc-retrospective.md). Autonomous authority ends here.

## Version History

- 1.0 · 27 December 2026 · Open the finite fibre capability after the Arc02 push and CI.
- 1.1 · 27 December 2026 · Accept the reviewed slice at 1e9b57e after the Rust 1.91 lint correction and retain the quartet and matched-bass evidence for composition.
- 1.2 · 27 December 2026 · Close Arc03 after independent package and composition review. The matched-bass action remains a musical experiment.
