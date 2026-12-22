# Slice 03 · Exclusive prefixes and a standard rotation policy

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Issued assignment](cc-prompt.md)

**Accepted 2026-12-22 after independent reproduction.** Provider base is accepted Slice 01 `cf645966426b5dd5fd81d038263c5b50729db2e5`; the accepted read-only adopter identity is `dbd48798122e05040bf69a40ab383f2eb416f09f`. This slice adds usable general arithmetic to the existing package and continuing CI source. Slice 04 owns adopter migration and final staged package pairing.

## Scope and authority

Duncan's Arc 01-only Autonomous Mode and exact models apply: CDC `/root/cdc`, GPT-6.1 Sol High, sole planning writer/index owner and independent slice verifier; CC `/root/cc`, GPT-6 Luna High, sole provider writer/index owner when issued. No substitutions or additional agents. Provider `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x` on `release/0.1.x`; all six project arcs accumulate there, with execution currently limited to Arc 01. Read-only adopter `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/discrete-maths-arc01`; protected main/dyad work remains untouched. No pushes, merges, tags, publication, remote mutations or workflow dispatch.

Permitted provider source/commit paths: `src/lib.rs`, `src/sequence.rs`, `tests/sequence.rs`, `README.md`, `NOTICE.md`, `.github/workflows/ci.yml`. Keep package 0.1.0, edition 2024, MSRV 1.91.0 and zero dependencies. Existing `cyclic` behavior/tests and distributed licences remain unchanged. No adopter edit in this slice. Local report/intake returns go through `/private/tmp` for CDC integration. Supporting artifacts are not expected; preserve a concrete failure fixture only if it is needed for reproduction, in the slice's `artifacts/` via CDC.

## Source-grounded design

At pinned mt-rs `f56c915b2afe715f7f21c0fb4fca24e4669d2d60:crates/mt/src/scale/mod.rs:312–320`, `Scale::absolute_intervals` emits zero and the running sum before each stored recipe step, returning n starts for n steps and excluding the terminal octave. The same body survives from historical `20c9f2ad846eb3126106c44b4f8b80bb6873fed3:src/scale/scale.rs`. Scale recipes have dynamic lengths 5–12 and validated totals of 12; descending MelodicMinor selects a different stored recipe but this method still accumulates it upwards. There is no period argument in the general operation because a raw recipe need not close a circle.

`quintal/modes.rs::rotate_steps` at base lines 262–269 manually rotates a fixed four-step array; callers use full rotations and mode deduplication. The existing `Scale::new` already delegates diatonic rotations to slice `rotate_left`. **Binding rotation disposition: delegate to the standard slice operation. Do not add a provider wrapper API that merely renames it.** Slice 04 replaces the OTH manual loop with copying the array and calling `rotate_left(n % 4)`. Mode identity/deduplication remains musical policy in mt-rs. An empty dynamic recipe has no rotations; a caller guards empty before modulo length. This policy discharges rotation delivery without a duplicate generic library wrapper.

## Binding public API and semantics

Expose `pub mod sequence` from `src/lib.rs`:

```rust
pub fn exclusive_prefix_sums(steps: &[u32]) -> Result<Vec<u32>, PrefixError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrefixError {
    Overflow { index: usize },
}
```

`Overflow.index` is the **zero-based output index** whose exclusive sum cannot fit u32. Implement Display and std::error::Error, including the index in the diagnostic. Inputs are borrowed and unchanged; output is a complete new Vec or an error, never a partial successful result. Empty input returns an empty Vec. Zero steps are allowed and yield repeated starts. Output length equals input length; output k is the sum of inputs strictly before k. No wrapping, modular reduction, sorting, cycle-total check or musical interpretation.

The final input does not contribute to an output, so its addition is deliberately not evaluated. `[u32::MAX,1]` succeeds with `[0,u32::MAX]`; `[u32::MAX,1,0]` fails at output index 2. This is intentional exclusive-output behavior, not permission to wrap. A singleton of any value yields `[0]`. The cyclic inverse's full-period validation remains a different contract.

Recommended implementation: allocate result capacity n, maintain u32 total, push total for each step; only if a next output exists, use `checked_add` on the current step and return Overflow at `index+1` on failure. Complexity O(n), one result allocation and O(1) auxiliary state, no unsafe/global state/I/O/concurrency. Alternative local factoring may preserve the complete observable contract. No unbounded numeric/iterator trait hierarchy or third-party dependency.

### Guideline decisions

Rust API-02 SHOULD (`guides/02-api-design.md`) supports slice borrowing and owned Vec output for a genuinely dynamic caller. EH-01/EH-04 MUST and EH-13 SHOULD (`03-error-handling.md`) support recoverable checked overflow through a matchable extensible error. DC-05 MUST (`13-documentation.md`) requires precise overflow conditions, including exclusion of the terminal step. PS-11 SHOULD/PS-12 MUST (`12-project-structure.md`) retain/test the selected compiler floor/edition. The standard rotation delegation follows the project's extraction rule rather than adding a parallel primitive wrapper.

## Concrete delivery and tests

1. Add documented `sequence` module, typed error and checked function as above. Include executable API examples for the major recipe `[2,2,1,2,2,2,1] -> [0,2,4,5,7,9,11]` and irregular nonclosed durations `[3,0,6,4] -> [0,3,3,9]`. Keep all existing cyclic source/tests unchanged.
2. Public-import tests must cover empty, singleton including MAX, zeros, the two worked recipes, `[MAX,0,1] -> [0,MAX,MAX]`, `[MAX,1] -> [0,MAX]`, `[MAX,1,0] -> Overflow{index:2}`, `[1,MAX,0] -> Overflow{index:2}` and a later first overflow. Test external non-exhaustive match, diagnostic index, repeated calls and unchanged input.
3. Enumerate all words over 0..=3 of lengths 0 through 6: exactly 5461 recipes. Compare each output k against a fresh u64 sum of the preceding input slice; convert only after checking range. This oracle has a wider independent accumulator and must not call the provider inverse. Verify counts and all output lengths. Boundary tests above independently cover actual overflow.
4. Demonstrate standard rotations of `[2,4,2,4]`: four requested rotations but two distinct words, and `[3,3,3,3]`: one distinct word. Empty recipe gives no rotations; guard it before remainder. Keep any mode deduplication in the client demonstration/test; add no wrapper public API.
5. Update README with both original gap/rhythm explanations and the new nonwrapping prefix distinction/rotation delegation. The manager explicitly requested directly pasteable Rust fences: remove README-only rustdoc-hidden `# Ok` syntax, use `.unwrap()` for known fixed inputs or a complete `fn main() -> Result<...>`; retain proper hidden lines in rustdoc. Compile and execute every complete README Rust fence as an external scratch program. Extend NOTICE with source-qualified scale lineage, verified original authors, transfer method and destination; do not erase gap attribution or either MIT notice.
6. Add provider CI workflow source, stable and exact 1.91.0 on Ubuntu, using checkout and Rust installation actions with read-only contents permissions. Each compiler job runs formatting, warnings-denied Clippy, all-feature unit/integration/doc tests, warnings-denied docs and verified `cargo package --locked`; include release integration tests for cyclic and sequence boundaries. Trigger definitions can cover `release/0.1.x`, main and pull requests; no publication job. Inspect YAML structure and actual command equivalence locally. Source authoring does not prove an actual hosted job ran; remote execution is unauthorised.

## Gates and package boundary

Use a new target root and record toolchains. Run the full Slice 01 provider command set at the committed candidate, plus `cargo test --locked --release --test sequence`; all must pass. Exact 1.91.0 all-feature tests include both modules. `cargo generate-lockfile` may be reproduced in an exact scratch copy and compared bytewise to avoid an unnecessary tracked-lock write. Check unchanged dependency graph and public cyclic behavior. Run `cargo package --locked --list` and clean verified `cargo package --locked`; extract outside both repositories, compare sources/tests/README/notices/licences with source, inspect normalized metadata and import both modules from a fresh external client. That client runs the original 16-pulse gap/reconstruction/equality/error cases, both prefix examples, empty/zero and terminal-overflow distinction, plus the rotation specimens. Record archive checksum, actual extracted manifest path and dependency tree. Preserve distinct command attempts and failure exits.

The continuing CI source is accepted through source review plus equivalent local commands. Actual remote runner results remain pending and are not waived. Recheck real source/branch/clean state and explicit six-file commit scope; no release/version increment or adopter lock change. Preserve current public gaps and all S01–S11 obligations.

## Assignment history and readiness

CDC inspected the scale recipe constructors/private state and original/current exclusive accumulation, existing standard scale rotations and manual OTH rotation, together with accepted provider exports. The public width, empty/zero/terminal-overflow behavior and error index above are resolved within the approved general-prefix scope; literal and independent finite checks distinguish them. **Author readiness complete.** Slice 02 is independently accepted at `dbd48798122e05040bf69a40ab383f2eb416f09f`; provider remains clean `cf645966426b5dd5fd81d038263c5b50729db2e5`. CDC rechecked exported API, source/lock preservation and coherent final pair. No unresolved public choice is delegated to CC.

**Current assignment — accepted.** `arc01-cyclic-structure/slice03-prefixes-and-rotation/cc-prompt.md`, issued 2026-12-22, no predecessor. No refinement pass executed.

| Issued | Prompt | Predecessor | Reason | Disposition |
|---|---|---|---|---|
| 2026-12-22 | `arc01-cyclic-structure/slice03-prefixes-and-rotation/cc-prompt.md` | none | General raw prefixes and standard rotation policy after first adoption | accepted at `03df7dc` |
