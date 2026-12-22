# Arc 02 · Coordinates and interval arithmetic

[Project 01](../project-plan.md) · [Composition ledger](ledger.md) · [First slice](slice01-signed-translation/slice-plan.md)

**Opened 22 December 2026.** Duncan asked Sophie to plan and initiate every remaining arc. Sophie owns the opening contract and first dispatch. The first authorisation covered Slice 01, with CC (GPT-6 Luna High) implementing and CDC (GPT-6.1 Sol High) reviewing. Further slices are planned here so that a provider function has a known musical use. No later assignment, remote action or release follows automatically.

## Joint preflight

Duncan authorised Autonomous Mode on 22 December 2026 through both Arc02 closeouts, including local commits and remediation. This supersedes the earlier Slice01 limit. Sophie owns arc design, opening handoffs, application and Git indexes. CC (/root/cc, GPT-6 Luna High) returns implementation patches and evidence from private exports. CDC (/root/cdc, GPT-6.1 Sol High) reviews independently and records retrospectives. These are the selected settings, with no substitution. Keep two contributors and expedited handoffs with at most five refinements. Stop at both local closes. No push, merge, tag, publish, version bump or Arc03 execution.

Use dedicated source worktrees `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.8.x` on release/0.8.x at `eac868ecdf78d2d1f202e5c854c2d11157c0e30f` and `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x` on release/0.1.x at `3c874e91f38fc4f2aff3432ed657dc3ce27821ce`. Both started clean. Planning starts at mt-rs 622eb6b and discrete-maths 69ffc4e. Keep all eight untracked Project07 outputs untouched. Preserve the original 0.7.3 reference 2439924 and preceding provider 03df7dc. Never patch a moving provider. Use stable 1.95.0 and 1.91.0, fresh archives and isolated targets. Registry-only packaging still requires the unpublished provider. Builds and staging follow the prior Project08 Arc01 closing report in mt-rs. Inspect the local planning instructions, both projects, prior close and versioned development guide. Apply collaboration-framework 3.2.0, project management, work verification, testing, stewardship and Rust guidance under `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`. Record every changed pin at handoff.

## Capability

B♯3 sounds at C4. C♭4 sounds at B3. A pitch class alone says where a note lands on the circle but loses the octave crossing. Make the signed displacement and the number of crossed periods available together, then let the musical caller retain spelling, register and its own failure rules. A percussionist moving pulse 1 back three places on a 16-pulse grid needs the same calculation. Keep distance to the same point (zero), next positive gap (a full turn), chromatic complement and the musical octave exception distinct.

## Inputs and ownership

Use the [accepted Arc 01 pair](../arc01-cyclic-structure/closing-report.md#hosted-ci-and-formal-closeout). The dependency-free provider at `03df7dc76fb8ae556ae3cf762ad037a73bc01314` already supplies a validated period, canonical coordinate checks, typed errors and an archive route. The adopter at `f2e07bba0cd460184f3bd1da4ebb594b2edda131` is the musical reference with the working development dependency. Its registry-only gate remains unsatisfied. Review the actual pins before every handoff. Preserve the historical reference `20c9f2ad846eb3126106c44b4f8b80bb6873fed3` for lineage, including corrected arithmetic which must not regress.

Keep one accumulating provider branch `release/0.1.x`. Coordinate with the mt-rs planning branch, Project08, at each adopter change. Project01 owns the mathematical law and provider proof. Project08 owns the one adopter diff, compatibility tests and migration decision per change. Link both ledgers to the same evidence with exact pinned commits. Never count a passing standalone API as adoption. The accepted Arc 01 adopter stays a reference while this first provider slice runs.

## Ordered delivery

1. **[Signed translation with carry](slice01-signed-translation/cc-prompt.md).** Produce an externally usable checked operation for arbitrary periods. Verify negative motion, multi-turn offsets and both signed extremes. No adopter edit.
2. **Pitch spelling and written register.** After Slice 01 acceptance, coordinate Project08's first coordinate adoption. Trace `Pitch::as_u8`, `note_from_spelling_and_absolute`, `Note::absolute_semitones` and `parse_midi_pitch`. Use the new operation for natural note plus accidental and exact decomposition of the spelling-adjusted coordinate. A nonzero remainder still rejects a mismatched spelling. Apply the written-octave bias and range checks in mt-rs. Preserve the i16 parser domain, signed i32 error payload and u8 written octave. Compare every letter × every i8 accidental, octave seams, extreme written inputs, MIDI 0/127 and just outside. Keep simple bounded linear arithmetic in std where justified.
3. **Modular distance and complements.** From the actual interval and chord clients distinguish the residue of a difference in 0..period from Arc 01's strictly positive distance. Reuse the accepted operation or std when enough. Add an API only for an independently useful unserved contract. Compare all residue pairs on small periods. Prove equal classes give zero here and a full turn in the ordered parser. Show how a negated displacement gives the complement without negating the minimum signed value in its own type.
4. **Intervals, keys and directed spellings.** Use one paired adopter change after the relevant provider acceptance. Follow the inherited inversion body and the current `Interval::invert` rule. Raw counts 0, 7, 12, 24, 255 yield 0, 5, 12, 0, 9 semitones respectively. Keep 12 → 12 in the caller. Check all 256 counts, both directions, each modal relative-major offset in `note/key_signature.rs`, scale traversal and chord identification. Keep quality, tables, preference, compound intervals and checked errors local.
5. **Harmonizer inputs and composition.** Trace target and voiced coordinates through `harmonize/candidates.rs` and all foundational residuals. Preserve MIDI, ranking and movement checks. Reconcile each mathematical operation and use site with Project08. Run the project compiler/feature matrix, package and real downstream proofs, original musical replay, and compare the [Arc 01 transcript](../arc01-cyclic-structure/artifacts/parity.rs) plus new coordinate specimens on the final same pair. Pass signed coordinate conventions to Arc 03. Leave normal forms, voicing optimisation and graphs with their roadmap owners.

## Review and endpoint

Each implementation needs a scoped ledger, attestation, independent verification, failures and dispositions. Follow [project proof requirements](../project-plan.md#adoption-proof-and-delivery). Accept composition only with matching provider and consumer commits, a fresh independent check and a project update. No approval to change a musical convention is implied. Record disagreements in the owning close and return to Sophie before a dependent dispatch. The current assignment ends at both Arc02 closes.

## Current position

Locally accepted on 22 December 2026 at discrete-maths `26ec9b1` and mt-rs `b932236` against 0.7.3 (`2439924`). See the [composition report](closing-report.md), [CDC verification](cdc-verification.md) and [retrospective](cdc-retrospective.md). The Autonomous Mode assignment ends here. No Arc03 dispatch or remote action.

## Version History

- **v1.3 · 2026-12-22.** Closed Arc02 locally with independent review of the source and staged archives. Recorded the registry and hosted checks still outstanding.

- **v1.2 · 2026-12-22.** Duncan extended autonomous execution to both full arcs. Use the Project08 release candidate for all new work.

- **v1.1 · 2026-12-22.** Signed carry and residue accepted with no API correction. The cross-check with all representable written notes supports the planned adoption. No consumer change in this slice.

- **v1.0 · 2026-12-22.** Sophie opened the arc and designed its first slice after the two successful hosted Arc 01 jobs. Incremental adoption is coordinated with mt-rs Project08.
