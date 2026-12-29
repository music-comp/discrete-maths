# Project01 · Arc08 · Slice01 · A first reader path

[Arc plan](../arc-plan.md) · [Ledger](ledger.md) · [Backlog DM-11](../../backlog.md#dm-11-readme-and-introductory-how-to)

Status: locally accepted. Deliver a concise, accurate README and progressive introductory how-to for a Rust newcomer using `music-comp-discrete-maths`, with one home for each lesson and a working package path. The reviewable candidate is distinct from Sophie’s integrated release and from a published crate.

## Authority and ownership

Duncan authorised paired README/how-to work in Autonomous Mode. Sophie coordinates the pair, writes preserved CC prompts, integrates source, owns Git planning commits, cross-repository checks, packaging and the long replay suite. Sol is CDC slice designer/overseer and independent slice reviewer; Luna (`luna_docs_dm`, GPT-6 High) implements. Sol writes only this slice’s `slice-plan.md`, `ledger.md`, `cdc-verification.md` and `cdc-retrospective.md`; no source edits, Git writes, remote actions or delegation. Corrections pass through Sophie for preserved prompt issuance. Independent verification uses `cdc-verification.md`; the later fresh composition reviewer remains a separate gate. No publication authority is implied. At intake, hosted macOS CI was pending, with the local start separately authorised by Duncan; the v1.1 note records the later Linux-only direction.

Baseline: `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.2.x`, release/0.2.x at `39fe0a5`. Compare against paired mt-rs release/0.9.x at `0ff677b`, without making mt-rs a prerequisite for this guide. Source status was clean at initial inspection. Revalidate HEAD and worktree state before review.

## Delivery and implementation shape

1. **S1 — Claims.** Read prose, rustdoc, comments, examples and the called implementation together. Verify public promises for domains, ordering, ties, units, ratios, rounding, errors, supported Rust, dependency version and release status. Fix each confirmed prose error at its origin; source defects require an authorised Rust repair and regression. Preserve inherited credit. A staged or pinned source recipe must say what it proves and must not imply crates.io availability.
2. **S2 — Lesson dispositions.** Account for every original README fenced example and substantive worked lesson by original heading/learning goal, including multiple snippets under a heading and the multi-file `examples/four_returns` program. Record the newcomer’s result, duplication assessment, keep/move/link/remove decision, destination and reason in the CC return evidence. A runnable example’s lesson gets a link plus complete run command, not a second inline copy in the how-to. Useful distinct lessons remain reachable; deletions need a teaching reason.
3. **S3 — Small README.** State audience, dependency, smallest working Rust integration, one or two everyday and distinctive capabilities (one example may cover several), direct how-to/example links, Rust compatibility, licence and attribution. Move inventories to rustdoc. Honour `cc-prompt-iteration01.md`: ordered CI/coverage/crates.io/docs.rs/MIT badges, explicitly dated/pinned measured coverage rather than a gate, and the supplied linked Music Comp image directly below them.
4. **S4 — Progressive how-to.** Start with a concrete question in a fresh Cargo project, complete prerequisites/files/commands and a first interpretable result. Use a small ordered collection and periodic motion to distinguish returning index from changing register; invite a prediction for downward crossing before checking it. Introduce one idea per step, variation, likely pitfall and deeper links. Keep abstract mathematics usable without music types, MIDI or mt-rs. Distinguish exact integers/ratios from approximations. Avoid copying a complete existing example’s lesson.
5. **S5 — Reader and delivery checks.** Execute all retained Rust snippets, commands and linked runnable examples on Rust 1.91.0 and stable with stated features. Follow README/how-to as an external reader in separate scratch projects. Check every local/remote target and anchor, including badges and image, GitHub view and Cargo package preview. The explicit Cargo `include` currently omits `docs/**`; include the guide/assets or give package-safe public links and verify the actual archive. All `four_returns` modules, data and rights notices must remain available. Sophie owns full package acceptance; Sol independently inspects preview reachability and reader reproduction.

## Verification and exit

The S1–S5 ledger is the acceptance contract. CC reports per-row evidence and exact candidate revision; an implementation report alone is proposed-done. Sol independently reads the diff and lesson map, uses fresh scratch/target directories outside source ancestry, reproduces the documented integration and tutorial on both compilers, runs retained commands/examples (excluding Sophie’s long replay suite), checks expected output and link/anchor/package reachability, and records precise observed scope and limitations. Custom validation code is Rust only; standard Cargo, Git, rustup and rg run directly. Keep Cargo targets/caches private and do not alter shared Cargo configuration.

Use existing canonical close/report evidence first. Supporting evidence needed for the lesson map or reproducibility belongs in this slice’s `artifacts/`; avoid redundant snapshots and routine per-command exports. Sol’s scratch is disposable; material independent observations go in `cdc-verification.md`. Retrospective follows review in `cdc-retrospective.md`, without pre-filling a successful verdict. All rows require independent disposition, with deferred external publication/platform gates visibly retained. Sophie owns arc bubble-up and integration.

## Assignment history

Current assignment: `arc08-release-documentation/slice01-reader-path/cc-prompt-iteration01.md`, additive header work to the original implementation assignment; both preserved prompts govern.

| Date | Prompt | Predecessor | Reason | Status |
|---|---|---|---|---|
| 2026-12-29 | `arc08-release-documentation/slice01-reader-path/cc-prompt.md` | none | Implement DM-11 reader path | accepted locally |
| 2026-12-29 | `arc08-release-documentation/slice01-reader-path/cc-prompt-iteration01.md` | `cc-prompt.md` | Duncan’s badges and linked image addition | accepted locally; additive |

## Version history

- v1.0 · 2026-12-29 · Sol authored S1–S5 design and independent review contract; reflects source inspection, backlog and Sophie’s ownership instructions.

- v1.1 · 2026-12-29 · Sol completed local independent slice acceptance and retrospective. Duncan’s later Linux-only CI direction supersedes the earlier pending macOS intent. Sophie reported both release runs green; mt-rs Linux-only run: https://github.com/music-comp/mt-rs/actions/runs/52580432118. Sol did not independently rerun hosted CI. Public new-document links remain pending delivery; registry handoff and fresh composition remain separate gates.
