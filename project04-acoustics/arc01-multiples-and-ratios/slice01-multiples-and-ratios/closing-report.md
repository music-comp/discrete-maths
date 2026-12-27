# D1 · CC proposed close

## Intake and scope

Base 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae, clean feature/acoustics worktree. Read the approved 7672de1 assignment, both project and slice plans and ledgers, repository instructions, source conventions, CI, README and Rust guidelines. No planning, release or remote changes.

Candidate a5914c38efcb53fa9af9e041984ba71f25ebdd3f, tree 0a430032d400bf6f4214227913150ffb62f4e36e. Clean worktree. Five files changed, src/lib.rs, src/ratio.rs, tests/ratios.rs, README.md and .github/workflows/ci.yml. No manifest, lockfile or version changes.

## Proposed slice evidence

| Row | Implementer evidence |
| --- | --- |
| S1 | Checked lazy multiples, inclusive range, direct products, bounded double-ended and nth access including u32::MAX. Tests cover 110 through 16, fractional base, singleton, nonfinite/negative/zero inputs, subnormal and overflowing products. |
| S2 | PositiveRatio validates and reduces u64 components. Exact u128 comparisons, cross-cancelled checked products, signed period counts. Tests reconstruct integer octaves 1–4096, powers and neighbours through u32::MAX, bounded fractional inputs and period boundaries. |
| S3 | Tests independently reconstruct with integer powers for periods 2, 3, 3/2, 5/3 and 7/5. Examples 3/4 and 10/9, negative carry, cancellation at u64::MAX and near-one overflow. |
| S4 | Explicit 128-step bound prevents non-progress. A representable t-step intermediate requires the period numerator raised to t to divide a product of two u64 values. Since the numerator is at least two, 128 steps cannot fit. Intermediate overflow is reported. |
| S5 | Rustdoc and README examples added, CI release test selection extended. Package list includes module and tests. Stable cargo package --locked verified the packaged crate. Independent package and README replay remain for CDC. |

## Verification

Both rustc 1.101.0 (stable) and 1.91.0 explicitly checked with rustc -V. Offline builds used separate target directories under /private/tmp/acoustic.QN7DPH7s/luna. Both passed cargo fmt --all -- --check, cargo clippy --locked --all-targets --all-features -- -D warnings, cargo test --locked --all-features including doctests, cargo test --locked --release --test ratios, and RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features. git diff --check passed. Stable cargo package --locked completed and verified 29 files. Initial stable Clippy flagged needless NonZeroU32::get before leading_zeros, corrected before final checks.

## Dependency choice

No new dependency. A private Euclidean gcd, two cross-cancellations and exact u128 cross products suffice for positive u64 components. This keeps the public and package dependency surface unchanged and avoids third-party constructors or conversion semantics. Exact intermediates must fit u64 after cancellation.

## Evidence and bubble-up

The commit holds source, tests, documentation and CI changes. Tool results and commands are in the implementing conversation. Request independent reproduction of the packaged API and README and an archive digest for M1. The implementing agent proposes completion of S1–S5 for review. DA and arc acceptance remain open, and M1 has not started.

## Coordinator decision · 27 December 2026

Accepted S1–S5 at `a5914c3` after [Sol’s independent verification](cdc-verification.md). The [retrospective](cdc-retrospective.md) records the verification correction. A separate [external client](artifacts/d-proof.rs) passed on both toolchains for 9,600 rational cases including 4,560 negative carries, 4,190 octave indices and 16,384 products. The 128-step bound applies to the reduced numerator of the period. For k steps its kth power must divide the product of the initial numerator and terminal denominator (or the opposite pair for negative carry). That power is at least 2ᵏ and the product is strictly below 2¹²⁸. Checked arithmetic may reject an unrepresentable intermediate earlier.

Use the stable archive with SHA-256 `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea` for both M1 toolchains. The stable and 1.91.0 unpacked file trees compare equal. The paired arc still requires independent composition with mt-rs.
