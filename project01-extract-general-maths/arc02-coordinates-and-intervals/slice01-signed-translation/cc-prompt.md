# CC assignment · Arc 02 / Slice 01

**Issued by Sophie on 22 December 2026.** Implement and locally commit the signed cyclic translation contract. You are CC, GPT-6 Luna High. CDC, GPT-6.1 Sol High, reviews independently. The authorised endpoint is this slice. The planning commit in the dispatch identifies the issued version. No advance, push, tag, publication or mt-rs mutation.

## Required intake before work

1. Read this file, [slice plan](slice-plan.md), [ledger](ledger.md) and [arc plan](../arc-plan.md) fully at issue. Read Scope and authority, Design and extraction rule, Adoption, proof and delivery, Completion and review in [Project 01](../../project-plan.md), with the current dated authority governing over historical limits.
2. Read the pinned provider's manifest, src/lib.rs, src/cyclic.rs, tests/cyclic.rs, README, NOTICE, LICENSE and .github/workflows/ci.yml fully. Check exact clean base on release/0.1.x, old export surface, included files, branch ownership and both toolchains. Inspect pinned adopter via git show at f2e07bb, crates/mt/src/note/pitch.rs lines 195–215 and note/mod.rs lines 212–234 under that src root. Inspect 20c9f2a:src/note/pitch.rs lines 132–147. Check attribution with git blame and history at those pins.
3. Use collaboration-framework Autonomous Mode and intake, Rust guidelines API-02, EH-01 and DC-01 as applied in the plan. Record actual loaded extents, data queries and missing or truncated evidence, recovering omitted material. Check out no other branch. Before editing, record a brief contract readback citing symbols and ledger IDs, especially the signed seam, zero shift and wide intermediate. If inputs agree proceed directly. Report conflicts to Sophie.

## Implementation and return

Work only in the provider and paths in the plan. Add cyclic::translate_with_carry(period: u32, start: u32, displacement: i64) -> Result<(i64, u32), CycleError>. Reuse validation in the existing order. Derive the signed quotient and canonical remainder from an already widened total. Document the range proof. Preserve prior semantics and credit. Add the specified independent walk, bounds, composition and error tests to the existing cyclic target. Include pasteable musical and rhythm examples. Do not transfer spelling or MIDI policy into the library.

Perform the [entire verification route](slice-plan.md#verification-and-handoff), including the clean committed package, archive consumer and actual paths. Self-review the exact diff. Commit only the enumerated files on the approved branch. Notify Sophie and CDC with the commit as soon as available. Return a proposed close in unique scratch with every row, failed attempts and remaining work. Sophie owns planning and all assignments. Stop at return. CDC will reproduce and judge your work independently.
