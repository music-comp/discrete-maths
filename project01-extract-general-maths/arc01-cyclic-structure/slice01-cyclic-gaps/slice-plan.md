# Slice 01 · Positive cyclic gaps and reconstruction

[Project](../../project-plan.md) · [Arc](../arc-plan.md) · [Ledger](ledger.md) · [Issued assignment](cc-prompt.md)

**Goal.** Supply a first independently usable Rust library. A caller can measure a forward interval, calculate the complete gap sequence of points in one period, or reconstruct the points in traversal order. A four-onset rhythm and an OTH chord scale use the same implementation. This slice delivers a reviewable provider candidate. Arc 01 Slice 02 owns consumer adoption and removal of old computations.

## Baseline and scope

At discrete-maths `9953e60e3bb129e6431753d3e30333b573b16067` only the title, MIT licence and ignores exist. Use the authorised clean `release/0.1.x` source worktree recorded in the project plan. Preserve the title and licence. Proposed deliverables are `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/cyclic.rs`, `tests/cyclic.rs`, `README.md` and `NOTICE.md`. No CI policy change, new runtime dependency, repository-wide formatter change or mt-rs edit. Validate the minimum compiler locally. A continuing CI matrix belongs with the provider's integration work.

At mt-rs `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`, paths below are relative to `crates/mt`.

- `src/chord/mod.rs:166–185` preserves supplied pitch order. Compare `src/chord/chord.rs:49–63` at `20c9f2ad846eb3126106c44b4f8b80bb6873fed3` relative to the old repository root. The positive-distance formula survives a change from unchecked parsing to typed errors. This slice derives a general operation, leaving the parser intact.
- `src/quintal/types.rs:50–63` establishes valid sorted distinct residues. `src/quintal/fiber.rs:43–52` and `src/quintal/modes.rs:235–244` repeat the consecutive differences plus wrap. `tests/quintal/test_fiber.rs:9–15` and `tests/quintal/test_modes.rs:14–19` both witness the C example.
- Preserve the original notice at the pinned mt-rs `LICENSE` in packaged `NOTICE.md` with repository, revision, historical lineage and adaptation credit. Leave the 2026 music-comp `LICENSE` untouched. Report what was adapted or newly written.

<a id="proposed-public-contract"></a>

## Public contract

The following sketch defines the observable surface under the approved plan. It has not been implemented or compiled. Put all items under `music_comp_discrete_maths::cyclic`. Use a dependency-free library, version 0.1.0, edition 2024, MSRV 1.91.0, MIT, linked to the repository with description and README. Include tests, notices and documentation in the package. Use a tracked lock for reproducible development.

```rust
pub fn forward_gap(period: u32, from: u32, to: u32) -> Result<u32, CycleError>
pub fn cyclic_gaps<const N: usize>(
    period: u32, points: &[u32; N]
) -> Result<[u32; N], CycleError>
pub fn points_from_gaps<const N: usize>(
    period: u32, start: u32, gaps: &[u32; N]
) -> Result<[u32; N], CycleError>

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CycleError {
    ZeroPeriod,
    Empty,
    OutOfRange { index: usize, value: u32 },
    NotIncreasing { index: usize },
    ZeroGap { index: usize },
    WrongTotal,
}
```

Implement Display and std::error::Error. Error variants and fields form the contract. Messages should identify the cause and report available indices and values. The exact English wording is local discretion. A single unsigned representation accommodates pitch classes and longer pulse counts. This increment accepts canonical coordinates. Signed reduction and arbitrary coordinate inputs are distinct future operations. Fixed-size arrays suit the existing four-note hot path and other compile-time counts. Dynamic recipe lengths remain a separate requirement in Slice 03.

## Semantics and implementation route

1. Reject period zero first in every function. Reject zero-length arrays next. Indices are zero-based. Do not normalise out-of-range input. Return the first out-of-range point left to right before testing ordering. For `forward_gap` indices 0 and 1 mean from and to. For reconstruction index 0 denotes the starting point.
2. For valid endpoints compute `to - from` if rising, otherwise `period - (from - to)`. The result lies in 1 through period inclusive. Equality returns a full period. Subtract before adding so the largest valid period is safe.
3. For `cyclic_gaps`, require strictly increasing points and return `NotIncreasing` at the first offending right-hand index. Preserve the cut at the first supplied point. Apply the same positive-distance primitive to each adjacent pair and the last-to-first edge. A singleton yields one full-period gap. Sorting silently would destroy the distinction between a stack and its set.
4. For `points_from_gaps` validate the starting coordinate first, then scan for the first zero gap, then require exactly one full period. Reject excess as well as deficit with `WrongTotal`. Decrease a remaining budget by checked subtraction so even a long invalid input cannot overflow. Start the output with `start`. Advance by each preceding gap modulo period, using a widened sum or safe subtraction at the seam. Consume the closing gap in validation and omit the repeated endpoint. An arbitrary start may wrap inside the array. Return the resulting traversal, never a sorted substitute.
5. Borrow inputs and produce complete new arrays. Pair calculation takes constant time. Array operations take linear time and constant auxiliary space beyond the result. No mutation, partial result, panic on declared invalid input, global state, I/O, concurrency, unsafe code or implicit musical defaults. Keep helper names and internal factoring local. Public names and failure ordering need an amendment if changed.

## Discriminating tests

Write integration tests using the external crate path. Put runnable examples at the public API and a short musical and rhythmic explanation in README. The following are expected results, independent of any prospective implementation.

| Call or setup | Required observation |
|---|---|
| `forward_gap(12, 7, 2)`, `(12, 4, 4)`, `(1, 0, 0)` | 7, 12, 1 respectively. A least-nonnegative difference fails equality. |
| Ordered windows on [0,7,2,9] | Three 7s. Feeding this array to `cyclic_gaps` gives `NotIncreasing { index: 2 }`. |
| `cyclic_gaps(12, &[0,2,7,9])` and reconstruction from 0 | [2,5,2,3] then [0,2,7,9]. |
| `cyclic_gaps(16, &[1,4,10,14])` | [3,6,4,3]. Starting at 10 with [4,3,3,6] yields [10,14,1,4]. |
| Period 12, points [7] | Gaps [12], reconstruction from 7 gives [7]. |
| Period 0 with empty input, then period 12 with empty input | `ZeroPeriod` then `Empty` for both array APIs. |
| Period 12 with [2,2,12], [2,2,7], endpoints (12,13) | `OutOfRange { index: 2, value: 12 }` before order, `NotIncreasing { index: 1 }`, then `OutOfRange { index: 0, value: 12 }`. Also exercise an invalid second endpoint. |
| Reconstruct at period 12 with start 12 and [0], then start 0 with [13,0] | Start error precedes zero gap. `ZeroGap { index: 1 }` precedes excess total. |
| Reconstruct from 0 with [5,6], [5,8], [12,12] or two maximum words at period 12 | `WrongTotal` in all four cases. Merely checking final residue accepts two laps. |
| Let M = u32::MAX. Sorted [1,M−1] at period M. Start M−1 with [2,M−2]. | Gaps [M−2,2]. Reconstructed [M−1,1]. No overflow in debug or release. |
| Every nonempty subset of a seven-pulse circle | 127 distinct subsets across cardinalities 1 through 7. Compare with a literal clockwise step counter. For each cut rotate the **gaps** and the start together and compare with the expected cyclic word. Check exactly 448 cuts. |

Exercise the named errors through the external API, including a wildcard for the non-exhaustive enum. Verify repeated calls leave source data unchanged. Avoid an oracle built by calling the inverse alone. The one-by-one walk and literal arrays independently constrain both directions.

## Engineering choices and proof

The Rust guidelines apply through the following sections. These are local skill paths under `rust-guidelines/guides/`.

| Guide and strength | Application | Check |
|---|---|---|
| `02-api-design.md` API-02 SHOULD | Borrow arrays and return owned values so a caller can reuse its coordinates | External tests reuse the same input after success and failure |
| `03-error-handling.md` EH-01 and EH-04 MUST, EH-13 SHOULD | Typed recoverable errors and an extensible public enum | Test invalid inputs and competing error causes through public imports |
| `12-project-structure.md` PS-11 SHOULD, PS-12 MUST | Set the adopter's compiler floor and a supported edition for the new crate | Run stable and 1.91.0 and inspect package metadata |
| `13-documentation.md` DC-05 MUST | Give each fallible operation a meaningful Errors section | Check docs and run the worked examples |
| `15-cargo/04-cargo-publishing.md` CG-PUB-01 MUST before publishing | Define identity, description, repository, licence and README early | Inspect the normalised manifest and archive. Publication is outside scope. |

From the dedicated provider worktree generate the initial lock and run these checks. Use a fresh target directory for package verification. Before a source commit `--allow-dirty` is acceptable only in an isolated candidate tree after confirming exactly the permitted files. Rerun clean at the recorded candidate before acceptance.

```sh
cargo generate-lockfile
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --release --test cyclic
cargo test --locked --doc
cargo +1.91.0 test --locked --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo package --locked --list
cargo package --locked
```

Extract the generated `.crate` outside both repositories. Inspect the package contents, licence and notice, manifest, exports, tests and README. Create a temporary external binary there with a path dependency to the extracted directory. Import the three functions, run the literal period-16 example and one invalid case, and confirm the resolved manifest in Cargo metadata. Inspect the normal dependency tree for zero dependencies. Record paths, checksums, toolchains, exits and short results in the return. Keep noisy build output and the temporary client out of the source and planning trees.

## Exit and assignment history

The [ledger](ledger.md) is the acceptance contract. CC reports per-row attestation and gaps in the slice closing report. CDC independently checks source and reproduces package and behaviour before accepting. Record newly discovered obligations, omissions and the adopter handoff, including the provider commit. Durable supporting artifacts are not expected. If a failure needs a retained fixture or log for reproduction use this slice's `artifacts/`, linked from the return. The original research archive remains unchanged.

**Author readiness.** Baselines, callers and test witnesses are identified above. The proposed contract, error precedence, arithmetic route, packaging and observable tests have been checked at design level. The code sketch is unexecuted. No material behaviour is left for CC to invent. Duncan approved the package name, version, Rust edition and compiler floor on 21 December 2026. Duncan has now approved the plan and Arc 01 implementation. CDC revalidated the clean provider/adopter pins, inherited chord formula, both OTH formulas and canonical constructor before issue; targeted Rust guide sections support the existing typed errors, borrowed arrays, edition/MSRV, docs and metadata decisions. Source-grounded recipe, interacting error order, concrete implementation route and independent literal/finite oracles satisfy author readiness. No held design choice blocks Slice 01.

**Current assignment** — `arc01-cyclic-structure/slice01-cyclic-gaps/cc-prompt.md`, issued 2026-12-21, accepted after CDC independent reproduction; no predecessor. Provider `release/0.1.x` at full base above, CC sole source writer with local commits limited to the seven named files. CDC alone edits/stages/commits planning and integrates CC's temporary return with attribution. Approved models and Arc 01-only authority are recorded in the project plan and issued prompt. Preserve issued text; corrections use numbered siblings. No refinement pass executed.

| Issued | Prompt | Predecessor | Reason | Disposition |
|---|---|---|---|---|
| 2026-12-21 | `arc01-cyclic-structure/slice01-cyclic-gaps/cc-prompt.md` | none | Approved first usable provider increment | accepted at `cf645966` |
