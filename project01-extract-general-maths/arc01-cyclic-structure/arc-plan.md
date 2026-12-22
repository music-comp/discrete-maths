# Arc 01 · Cyclic structure

[Project 01](../project-plan.md) · [Arc ledger](ledger.md) · [First slice](slice01-cyclic-gaps/slice-plan.md)

**Status — independently closed 2026-12-22.** All four slices/fifty rows and A01–A10 are accepted at provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314` and adopter `f2e07bba0cd460184f3bd1da4ebb594b2edda131`. CDC `/root/cdc` (GPT-6.1 Sol High) reviewed CC `/root/cc` (GPT-6 Luna High); the independent manager accepted assembly `66b23b4880e51a8da0895388348980ebb83b30c5` in the [final close](closing-report.md#independent-final-verdict). Both task source worktrees are clean/read-only. The [hosted provider check](closing-report.md#hosted-ci-and-formal-closeout) passed after independent acceptance. Registry integration and hosted adopter checks remain separate. Original source pins remain historical witnesses in the project plan.

## Capability

Give any Rust client the ability to measure strictly positive forward distances, decompose a circle and recover the traversal from its starting point. Then put the same operations to work in the existing chord reader, scale recipes and OTH modes. By arc close a caller can answer a rhythm question without importing mt-rs and a musician can still use `mt` without knowing about the dependency change.

## Three distinct contracts

| Input and interpretation | Result | Owner |
|---|---|---|
| C G D A as a sequence, residues 0 7 2 9 | Adjacent positive distances 7 7 7. No return edge. This is an interval computation, not a promise the triadic parser recognises the stack. | Ordered pairs in the chord adapter |
| C G D A as a chord scale | Canonical 0 2 7 9 gives 2 5 2 3 including wrap. The original order still matters elsewhere. | PcChord canonicalisation then the general circle routine |
| Major-scale recipe 2 2 1 2 2 2 1 | Exclusive starts 0 2 4 5 7 9 11 | Generic prefix calculation then typed Interval construction |

Do not force one sorted, unique-set representation on all three. In particular a repeated endpoint contributes one complete period to a positive directed gap, a canonical point set rejects duplicates, and an exclusive prefix need not complete a circle.

## Slice sequence

### 01 · Positive cyclic gaps and reconstruction

[Plan](slice01-cyclic-gaps/slice-plan.md) · [Ledger](slice01-cyclic-gaps/ledger.md) · [Issued assignment](slice01-cyclic-gaps/cc-prompt.md)

Produce the first usable Rust package in discrete-maths. It supplies checked forward gaps, sorted cyclic partitions and reconstruction from a specified start. Demonstrate a rhythm and a pitch-class example against the extracted package. No mutation of mt-rs. This gives Slice 02 a tested dependency with both kinds of gap.

### 02 · Use the shared operations in chords and modes

Consume the accepted Slice 01 provider by exact reviewed source identity under the [development route](../project-plan.md#adoption-proof-and-delivery). In a separate clean mt-rs worktree update `crates/mt/Cargo.toml` and the candidate lock deliberately. Use the inherited ordered calculation in `chord/mod.rs::Chord::from_string` as the first migration. Replace the paired difference formula with positive forward gaps. Keep comma removal, token validation, length check, order, first error and pattern lookup. `C E G` stays major, `B D# F#` wraps to the same 4,3 pattern, and `C C` still reaches `UnknownIntervalPattern([12])`. Bad tokens fail before the maths runs.

Use the same package for `quintal/fiber.rs::ChordScale::new` and `quintal/modes.rs::pc_chord_step_sequence`. Preserve `PcChord::new` range-before-sort-before-duplicate behaviour, the four-byte arrays, strict wire revalidation and the infallible API on already validated chords. Centralise the checked widening and lossless narrowing in one private adapter. Prove the preconditions for any unreachable error. No new externally visible error or invalid-value fallback. Check all 495 four-class sets, with input permutations through the unsorted constructor, plus duplicate, out-of-range, corrupt Serde and Q777 mode examples. Retain the known multiset collision as a negative control.

Record the provider and adopter commits, actual resolved path, historical chord lineage, removal sites, caller tests, CLI examples and candidate-only build instructions. No global Cargo configuration. This is the first cross-repository adoption. It establishes the route reused in later arcs.

### 03 · General exclusive prefixes and rotations

On the accepted provider add the non-wrapping, checked exclusive-prefix operation required by `Scale::absolute_intervals` and expose only needed rotation semantics. Distinguish a raw recipe from the validated closed-cycle inverse. Use standard slice rotation where it suffices. Define width, zero-length, overflow and repeated-pattern contracts against the actual caller before opening. A scale and an irregular rhythm must both work. A uniform pattern may have fewer distinct rotations than members. Recheck the original gap client against the new package. Add the continuing provider CI checks for stable and 1.91.0 with formatting, lint, tests, docs and package validation, keeping external workflow runs separately authorised. This slice depends on the Slice 01 domain, with Slice 02 adoption experience informing the actual surface.

### 04 · Migrate scale accumulation and repeated cyclic logic

Update the adopter to the accepted Slice 03 provider. Replace the exclusive running sum in `scale/mod.rs::absolute_intervals`. Trace the unchanged arithmetic back to `src/scale/scale.rs` at `20c9f2a`. Keep descending recipe behaviour, interval vocabulary, key signature and note production separate. Reuse the accepted rotation/prefix operations where applicable in modes and related consumers. Review other duplicated step logic, including quartal re-exports. Allocate any outstanding signed coordinate, normal-form, duality and candidate-ranking questions to the named later arc.

Run the joint staged package and public client checks from the project plan on the same pair. Include live examples for cyclic gaps, chord strings, scales and OTH identification. Leave enough evidence for Arc 02 to take the exact accepted provider/adopter pair forward. Source pairing can be validated before registry publication. Record actual unpatched packaging status independently.

## Accepted handoff and follow-through

- Slice 01: accepted provider `cf645966426b5dd5fd81d038263c5b50729db2e5`; [independent review](slice01-cyclic-gaps/cdc-verification.md), [CC close](slice01-cyclic-gaps/closing-report.md), [retrospective](slice01-cyclic-gaps/cdc-retrospective.md). All 13 slice rows reproduced. At that handoff the adopter was clean at `f56c915`, before Slice 02.
- Slice 02: accepted adopter `dbd48798122e05040bf69a40ab383f2eb416f09f`; [independent review](slice02-chords-and-modes/cdc-verification.md), [CC close](slice02-chords-and-modes/closing-report.md), [retrospective](slice02-chords-and-modes/cdc-retrospective.md). All twelve rows reproduced after one documentation refinement. Reuse the verified **subshell-scoped disposable CARGO_HOME** for all nested native checks; wrapper-only recipe failed. Unpatched native packaging remains blocked by unpublished provider.
- Slice 03: accepted provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314`; [independent review](slice03-prefixes-and-rotation/cdc-verification.md), [CC close](slice03-prefixes-and-rotation/closing-report.md), [retrospective](slice03-prefixes-and-rotation/cdc-retrospective.md). Eleven rows reproduced. Slice 01 README watch item is complete, with all four fences externally executed. CI source delivered; hosted runs remain unobserved.
- Final Slice 04 uses the dynamic prefix API for raw Scale recipes and the existing allocation-free cyclic inverse for validated four-gap OTH modes, with standard slice rotation. This resolves the source-grounded draft tradeoff without changing public musical behavior.
- Slice 04: accepted final pair `03df7dc` + `f2e07bb`; [independent review](slice04-scale-and-composition/cdc-verification.md), [CC close](slice04-scale-and-composition/closing-report.md), [retrospective](slice04-scale-and-composition/cdc-retrospective.md). Fourteen rows reproduced, final package/music proof complete, unpatched registry/hosted gates remain explicitly separate.
- Slice 02 draft was prepared before acceptance solely to reduce handoff delay; it becomes executable only with the accepted provider pin recorded on issue.

## Independent composition probe

The manager `/root` authored [artifacts/parity.rs](artifacts/parity.rs) and requested its verbatim retention for the unique independent complete public-output comparison. It covers all 20736 ordered four-PC inputs, including invalid repetitions; 1728 named triples and eight edge strings; 3240 scale requests; full public mode snapshots and the known collision. Passing slice assertions alone cannot reconstruct this transcript. Compile the unchanged fixture separately against default-feature predecessor and accepted-candidate rlibs using the check-harmony rustc dependency flags; write stdout only to temporary transcripts and compare them. No supporting transcript logs or additional script are retained. Actual manager observations, exact pair/recipe and the accepted A10 verdict are in the arc close.

## Composition and review

Each change carries its own tests, public documentation, notice handling and applicable package checks. The project [adoption and evidence rules](../project-plan.md#adoption-proof-and-delivery) apply. Store evidence in the owning slice, preserving failed attempts and the input pair. No later slice may rely on an unaccepted interface. If a consumer exposes a flaw in a proposed generalisation, return it to the owning scope with the regression case. Re-run affected checks when the provider changes.

At arc close CDC checks the [ledger](ledger.md), reviews all four closes, runs the same client and musical cases against the combined pair and accounts for omitted work. A fresh independent context or Duncan verifies the composition with attribution in `closing-report.md`. The handoff contains accepted revisions, an explicit integration recipe, proof of both inherited adoptions, coverage dispositions and open findings for the project ledger.

## Version History

- **v1.8 · 2026-12-22.** Recorded both successful hosted provider jobs at the accepted commit and confirmed formal closeout.

- **v1.7 · 2026-12-22.** Independent manager `/root` accepted assembly `66b23b4`, reconciled A01–A04/A09/A10 and independently reproduced A05–A08. Arc 01 closed; P01 bubbles up done, remaining project rows open. Endpoint reached; no later-arc/external action authorised.
- **v1.6 · 2026-12-22.** Slice 04 independently accepted final pair with all fourteen rows. All four slices/fifty rows are accepted. Arc assembly/retrospective prepared for the manager, with A10 and arc ledger open until explicit final review. No roadmap or authority expansion.
- **v1.5 · 2026-12-22.** During Slice 04 verification the manager requested retention of the unique independent public-output parity fixture. It is preserved verbatim at arc scale; this adds a reproducible witness, not implementation scope or a pre-emptive A10 verdict.
- **v1.4 · 2026-12-22.** Slice 03 accepted exact provider with new raw prefixes, standard rotation policy, proven README examples and CI source. Four-slice scope unchanged. Slice 04 issued with the manager-selected fixed-cycle inverse for OTH starts; final staging/arc gate still open.
- **v1.3 · 2026-12-22.** Slice 02 accepted at exact source pair with two operations adopted at three sites. Corrected the local patch mechanism after real nested-tool failure, preserving failed attempts and registry-only gate. Four-slice capability/sequence unchanged; Slice 03 issued.
- **v1.2 · 2026-12-21.** Slice 01 independently accepted with the exact provider handoff. No capability, sequence or scope amendment needed; Slice 02 now opens against accepted exports. Recorded Slice 03 README presentation follow-through.
- **v1.1 · 2026-12-21.** Activated all four slices under Arc 01-only authority. Provider destination is `release/0.1.x`; adopter is the isolated `project01/discrete-maths-arc01` worktree. Fresh arc composition and mandatory retrospectives remain required.
- **v1.0 · 2026-12-21.** Initial four-slice proposal. Separate provider and consumer changes keep each diff within one repository. The arc owns the evidence that they work together.
