# Slice01 · Multiples and ratios

[Arc](../arc-plan.md) · [Ledger](ledger.md)

Deliver `ratio` with two compatible paths. The general path accepts a positive rational q and a rational period P > 1. Emit coprime r and signed k satisfying q = r P^k, 1 ≤ r < P. The specialised path takes an integer multiplier and an octave, with total handling for every positive u32. The numerical path yields physical values in ascending index order, one direct multiplication per term, after validating the entire range. No music-specific types.

The coordinator reviewed the manifests, existing source exports and sequence errors, the dependency implementation of checked rational arithmetic, both ledgers and the downstream Hz contract. CDC owns independent reproduction and the recommendation for M1. The final decision belongs to the coordinator after package review. No change to project-wide scope. Preserve evidence in `artifacts/`.

## Assignment history

- 27 December 2026 · Initial design for the paired Arc01 preflight. No assignment issued yet. Check warning-denied Clippy on both compilers before proposing completion.

- 27 December 2026 · [First assignment](cc-prompt.md) issued to Luna after worktree and pin checks. Sol reviews the arithmetic and the package independently.
