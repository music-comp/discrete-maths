# Arc02 · slice03 · Modular distance and complement

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

In discrete-maths src/cyclic.rs add forward_distance(period: u32, from: u32, to: u32) -> Result<u32, CycleError>. This serves canonical-coordinate callers NoteLetter::distance_to (seven), Interval::between and Chord::identify (twelve) and independent rhythm offsets. Unlike a signed displacement, both input coordinates require validation. Reuse forward_gap with a full-turn-to-zero conversion or a shared checked implementation. Preserve its error order and strictly positive contract. Avoid addition overflow at u32::MAX. No new complement API. Reverse a canonical endpoint to zero or negate an already widened byte. For i64::MIN first reduce via translate_with_carry(period,0,d), then take the reverse distance to zero. No unchecked signed negation.

Keep edition, versions, dependencies and lock unchanged. Scope to cyclic module, tests/cyclic.rs, README examples and NOTICE.md credit. Trace the three current mt callers via 32763148, 42ece45a and 263d1bca and the inherited inversion a474afa (Henry Sloan). Preserve existing notices. Document the independently written rule, distinguishing it from the musical octave convention. No changes in mt-rs.

Provider 3c874e91f38fc4f2aff3432ed657dc3ce27821ce and mt-rs 8b7b964e8ba09a7ee45ac9ef474e0fd59b047068. Counterpart at `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project08-discrete-maths-migration/arc02-coordinates-and-intervals/arc-plan.md`. Project01 owns this provider increment. The mt-rs reference is read only.

Use an independent stepping or widened subtraction oracle on all pairs of periods 1 through 32, and explicit u32::MAX boundaries. Check from before to and zero period before either. Compare translation and both gap conventions. Demonstrate MIN and MAX complements without overflow. Run all seven CI commands per toolchain in fresh directories, include an external package client. Record actual failures and recoveries.

Sophie owns application and the Git indexes. CC returns a proposed report. CDC verifies every row independently and writes a retrospective. Record scope findings and resolutions before dependent work. Keep necessary reusable proof under artifacts/ in the owning slice.

## Assignment history

2026-12-22 · Sophie prepared the initial handoff for dispatch with the planning revisions. Preserve this prompt. Issue numbered refinements only on findings.
