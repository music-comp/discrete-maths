# D1 independent CDC verification

Author: Sol, assigned independent CDC, OpenAI GPT-6.1 Sol High. Date: 27 December 2026. Implementer: Luna, OpenAI GPT-6 Luna High. This reviewer authored no production changes.

**Verdict: PASS; no blocking findings.** Recommend accepting provider slice S1–S5 locally and handing the reviewed unpacked package to M1. Provider arc composition A3 and paired acceptance still require the actual M1 adoption and fresh pair review. This record does not close Project04 or establish publication.

## Reviewed identity and scope

- Source base: `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae`.
- Reviewed commit: `a5914c38efcb53fa9af9e041984ba71f25ebdd3f`.
- Tree: `0a430032d400bf6f4214227913150ffb62f4e36e`.
- Source: `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/feature-acoustics`, clean before and after review.
- Contract: approved planning `7672de1`, Project04 D1 / DA01–02, Arc01 and slice S1–S5, Project10 M1 boundary, both applicable repository instructions.

Read every changed file at the exact pin: `src/ratio.rs`, `tests/ratios.rs`, `src/lib.rs`, README and CI. Also inspected source conventions, manifests, the cached checked-rational alternative, the replay runner and Luna's proposed close. The patch adds the module and release-test selection without modifying prior APIs, workflow triggers, manifests, lockfile or versions. Project03's release line was untouched.

## Independent reproduction

Both `/verified` replays and both additional release-profile oracle executions exited zero. Full transcripts are `d-stable.log`, `d-msrv.log`, `d-stable-probe-release.log` and `d-msrv-probe-release.log` in the temporary review workspace. The archived probe is [here](artifacts/d-probe.rs). Reproduction commands:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable /private/tmp/acoustic.QN7DPH7s/verified /private/tmp/acoustic.QN7DPH7s/sol/d-stable provider /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/feature-acoustics /private/tmp/acoustic.QN7DPH7s/sol/d-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 /private/tmp/acoustic.QN7DPH7s/verified /private/tmp/acoustic.QN7DPH7s/sol/d-msrv provider /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/feature-acoustics /private/tmp/acoustic.QN7DPH7s/sol/d-probe.rs
```

| Check | Stable | MSRV |
| --- | --- | --- |
| Effective rustc | 1.101.0, `4fe83d837` | 1.91.0, `f8297e351` |
| Effective Cargo | 1.101.0, `6b5fa4792` | 1.91.0, `ea2d97820` |
| fmt; locked all-target/all-feature Clippy with warnings denied | pass | pass |
| Locked debug and full release suites | 54 tests + 26 doctests in each profile | 54 tests + 26 doctests in each profile |
| Warning-denied docs; package list, package build and unpacked build | pass | pass |
| External client using unpacked README | 19 doctests | 19 doctests |
| Independent public-client oracle, debug and release | pass | pass |

`git diff --check` passed. All packaged source and README bytes were compared by the runner; separately compared every packaged test file with the pinned source. Packaged VCS metadata names the reviewed commit. Cargo's external-client tree selects the unpacked provider directly, with the existing petgraph dependency and no dependency back to mt-rs.

**Toolchain correction:** merely changing RUSTUP_HOME while leaving `RUSTUP_TOOLCHAIN=stable` selected 1.101.0 in both homes. This reviewer detected that before replay, informed the coordinator and implementer, then used explicit `1.91.0`. The verified runner prints and asserts effective versions. The matrix above contains two distinct actual compilers.

## Ledger evidence and arithmetic judgment

| Row | Independent evidence |
| --- | --- |
| S1 | Direct products checked bit-for-bit for 110 through 16, fractional and tiny bases; singleton, invalid domains and overflow. Constant-space state confirmed by source. Forward/backward `nth` reaches and exhausts `u32::MAX` without traversing billions of items. |
| S2 | Oracle independently reconstructs 4,155 distinct octave inputs, including 1–4096, every power-of-two neighbourhood and `u32::MAX`. Canonical constructors and numerical ordering checked independently, including 4,096 large-component comparisons. |
| S3 | Oracle enumerates exponents −32…32 using u128 powers and integer inequalities, independently of the implementation loop. It tests all n,d=1…32 and periods a/b with 2≤a≤8, 1≤b<a: 28,637 exact results and 35 expected unrepresentable results. Includes signed carry, fractional periods and exact boundaries. |
| S4 | Near-one periods at u64 limits, positive/negative carry, large cancellable operands and invalid components tested in both profiles on both compilers. All expected errors occurred. No floating comparison controls rational reduction. |
| S5 | Both complete compiler/package matrices, warning-denied documentation, external README tests and independent unpacked-package clients passed. Five-file scope and unchanged dependencies verified. |

Manual private arithmetic is acceptable here: validated private state, Euclidean gcd, cross-cancellation before checked u64 products and exact u128 comparisons suffice. No third-party constructor invariants leak into the public API. The implementation documents its u64 intermediate limit.

The 128-step bound is sound. Write the reduced period as a/b with a>b≥1. After t divisions, a^t divides a product of the input numerator and intermediate denominator; after t multiplications, it divides a product of the intermediate numerator and input denominator. Coprimality of a,b gives these divisibilities. Those endpoint products are at most `(u64::MAX)^2 < 2^128`, while a≥2. A representable 128-step intermediate is impossible. The counter cannot approach i64 overflow.

## Package identity and remaining boundary

| Packaging compiler | SHA-256 of `.crate` |
| --- | --- |
| Stable | `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea` |
| 1.91.0 | `9be042ed07201f1a3a2ae152c818df8ce6e713059fd8fe687793db51fe211e47` |

Both archives contain 29 files; `diff -qr` found their entire unpacked directories byte-identical. Archive digests remain distinct and must be recorded separately. A reviewed handoff is available at `/private/tmp/acoustic.QN7DPH7s/sol/d-stable/dist/music-comp-discrete-maths-0.1.0`; its archive is under the same run's `target/package/`.

This evidence reuses the local offline registry cache. It proves local package/API behaviour, not clean registry resolution, hosted CI or publication. General reduction is bounded by u64 representation; the oracle is exhaustive only over its stated grid, with separate boundary cases and source reasoning. M1 must identify the exact chosen archive and resolved package before A3 or paired closure. DA07–10 remain checkpoint obligations beyond this provider slice.
