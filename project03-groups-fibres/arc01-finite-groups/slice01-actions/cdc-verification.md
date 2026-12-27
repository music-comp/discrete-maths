# CDC verification · Project03 Arc01 Slice01

**Verdict: accept the pinned slice implementation. All six slice ledger rows are done, independently reproduced. No blocking or unresolved findings.**

Reviewer: assigned OpenAI Codex Sol High independent CDC context, `/root/sol01`, separate from GPT-6 Luna High CC and the coordinating context. This is the Autonomous Mode slice review; it does not substitute for fresh arc composition review or Operator acceptance at the project gate.

## Assignment and source identity

- Assignment: `arc01-finite-groups/slice01-actions/cc-prompt.md`, initial planning revision `cc1f15b`, together with its slice plan, six-row ledger, arc plan/ledger and project plan.
- Baseline: `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae`.
- Reviewed candidate: `0a452fe4766fbbfa397cf54ee17af9196806f51b`.
- Reviewed tree: `3178e574a12514f44788735e4b33395b733f14e7`.
- Source: `/private/tmp/dmgroups.E4KfaAGP/candidate`, clean before and after reproduction; HEAD/tree rechecked after the source, release and package checks.
- Actual compilers: `rustc 1.101.0 (4fe83d837 2026-12-22)` and `rustc 1.91.0 (f8297e351 2025-10-28)`; stable Cargo `1.101.0 (6b5fa4792 2026-12-16)`.
- All reviewer-created programs and mutable build roots are under `/private/tmp/dmgroups.E4KfaAGP/sol`. No implementation, canonical planning, index, commit or remote mutation by this reviewer.

Read all five changed files: `src/group.rs`, `src/lib.rs`, `tests/groups.rs`, `README.md` and `.github/workflows/ci.yml`. The diff has exactly the five authorized paths. Manifest/dependency/version remain unchanged. Read the implementer's proposed completion, then checked its claims against source and executed evidence. The project/arc mathematical contracts and Rust-only instructions remain binding.

## Ledger walk

| ID | Status | Independent evidence and interpretation |
|---|---|---|
| S1 | done | Reviewer [artifacts/independent.rs](artifacts/independent.rs), `exhaustive_permutation_laws_and_invalid_images`, independently enumerates all permutations through degree five and compares every product/inverse to raw-vector function composition. Enumerates all degree-one-through-four image lists over `0..=degree`, rejecting exactly non-bijections; checks out-of-range `usize::MAX`, empty degree, mismatched degree, checked application and both multiplication orders. Source checks bounds before indexing and keeps invariant fields private. Passed on both compilers, against source and unpacked package. |
| S2 | done | `all_s3_generator_subsets_and_capacity_boundaries` independently closes every one of the 64 S3 generator subsets, compares exact element sets, identifies all six distinct subgroups, and checks every capacity 0 through 7. Tests redundant generators, repeatable order, degree mismatch and `usize::MAX` capacity without limit-sized reservation. Separate impossible-materialisation test checks `DegreeTooLarge` and zero-budget rejection at `usize::MAX` degree. Candidate's S4 exact-24 / insufficient-23 tests also reproduced. Source checks duplicates before charging the capacity and exhausts the frontier before success. |
| S3 | done | `exhaustive_s3_assignments_distinguish_maps_from_homomorphisms` checks all 7,776 identity-fixing S3→S3 assignments against a raw-vector multiplication-table oracle; exactly ten homomorphisms are accepted. Every rejected identity-fixing assignment reports multiplication failure. Inversion on noncommuting S3 is rejected as an anti-homomorphism; nonidentity identity images and wrong degrees are rejected separately. Every correct-degree assignment evaluates each source map exactly once. Empty/disconnected/trivial actions distinguish missing witnesses from invalid indices, including `usize::MAX`, and reject same-degree nonmembers. Kernel/image expectations are independently derived, rather than read from production queries. |
| S4 | done | `s4_pairings_keep_all_source_elements_and_check_every_query` independently enumerates all 24 source permutations and canonicalises all three unordered pairings. Checks all induced maps, all stabiliser elements, exact kernel elements, every point-pair witness and repeatability. Counts are 24 source, 8 per stabiliser, 4 kernel, 6 image; each induced map has four source preimages. Callback evaluation remains 24 after all queries. README's I9 slot reversal is consistent with the explicit pairing action. |
| S5 | done | Read the entire `complete_ti_catalogue_matches_direct_arithmetic` test and compared all fourteen Q seed triples to canonical `artifacts/03-mathematics-in-mt-rs.md` rows Q777 through Q688. Reproduced it in both full debug suites and both complete release lists: disjoint seed orbits give 228 sets and histogram 2/6/6, all 5,472 images match integer modular arithmetic, all 228 orbits/stabilisers match independent direct enumeration, and I9 fixes the set while reversing the supplied stack. This is independent execution/inspection of the shipped test; the separate real mt-rs catalogue client belongs to coordinating and fresh arc composition review, not this reviewer's authored probe. |
| S6 | done | Both toolchains pass complete locked debug tests (54 unit/integration plus 23 rustdoc = 77), the exact 53-test CI release list, fmt, all-target/all-feature warning-denied Clippy and warning-denied rustdoc generation. Both independently package and verify a 29-file archive. Archive list includes new module, group tests, all existing tests, README, notices and lockfile. Stable archive's `.cargo_vcs_info.json` records the exact reviewed commit. A separate client outside the source tree depends on that unpacked package: all six reviewer probes and all nineteen README examples pass on both compilers. Inspected CI retains all prior gates and adds release/0.2.x and groups. `git diff --check` passes and source remains clean. |

No deferrals or no-ops; opening and reviewed row counts are both six. No correction iteration was needed.

## Reproduction record

All Cargo checks used `--offline`. Source/package checks used `--locked`. The initial independent client and packaged client generated their local lockfiles on first invocation; subsequent executions used `--locked`.

Source commands use manifest `/private/tmp/dmgroups.E4KfaAGP/candidate/Cargo.toml` and the following two independent prefixes:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current CARGO_TARGET_DIR=/private/tmp/dmgroups.E4KfaAGP/sol/project-stable cargo +stable
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup CARGO_TARGET_DIR=/private/tmp/dmgroups.E4KfaAGP/sol/project-msrv cargo +1.91.0
```

With those prefixes, independently executed `fmt --all -- --check`, `test --offline --locked --all-features`, `clippy --offline --locked --all-targets --all-features -- -D warnings`, and `doc --offline --locked --no-deps --all-features` with `RUSTDOCFLAGS=-Dwarnings`. Every command passed on both toolchains. The exact release selection was:

```text
test --offline --locked --release --test cyclic --test sequence --test finite --test finite_actions --test induced --test traversal --test graph --test optimisation --test geometry --test choice --test groups
```

Package checks used `package --offline --locked` with `sol/package-stable` and `sol/package-msrv` as their distinct targets; `package --offline --locked --list` was also inspected. These are isolated Cargo-unpacked package roots, away from the source checkout.

Independent source-client checks used manifest `sol/Cargo.toml`, test `independent`, and separate `sol/target-stable` / `sol/target-msrv` targets. Packaged checks used `sol/package-client/Cargo.toml`, dependency `../package-stable/package/music-comp-discrete-maths-0.1.0`, and separate `sol/packaged-client-stable` / `sol/packaged-client-msrv` targets. That client includes the packaged README as crate docs through Cargo and uses this reviewer's probe as an integration test. The first stable client run emitted an unused normal-dependency warning in the scratch manifest; moving the test-only dependency to `[dev-dependencies]` removed it, and both final runs passed cleanly. This was reviewer harness metadata, not a candidate defect.

## Design and bounds assessment

The group budget limits distinct acting elements including identity. It does not bound degree, attempted products or callback work. This limitation is explicit in API/README documentation. Identity allocation is checked in `PermutationGroup::new`; other ordinary allocations use Rust's standard allocator, and the standalone infallible identity constructor documents its allocation-capacity panic. There is no flattened unchecked |G|² size calculation or user-limit-sized reservation. `FiniteAction` validates all pairs and clones the checked source group, so cached maps cannot be detached from their source-element identities by later mutation.

The group/action facility is a cohesive new module. Existing 0.1.0 definitions are unchanged, and their full suites pass. No graph representation or new dependency was introduced merely to enumerate products. Public typed errors distinguish malformed permutations, incomplete closure, invalid action laws and bad indices. Valid unreachable point pairs return `Ok(None)`.

## Artifact inventory and bubble-up

- Reviewer durable probe: `artifacts/independent.rs`, prepared from signatures before the candidate was pinned and executed only after the exact hash was provided. The source version prepared initially contained five tests; the final pinned review added the sixth checked-materialisation test. Preserve the final six-test file from `sol/tests/independent.rs`.
- Coordinator separately retains `artifacts/catalogue.rs` and `artifacts/matrix.rs`; their authorship and execution evidence belong to the coordinator's records. This reviewer does not claim those programs or downstream results as personally executed.
- CC's proposed completion remains its separately attributed closing report. The coordinator owns canonical integration, ledger dispositions and artifact placement. This reviewer supplies these records from scratch under the explicit assignment override.

The slice delivers its assigned finite symmetry capability: construct checked permutations, enumerate a bounded complete group, validate an action, then inspect orbits, stabilisers, kernel, image and actual witnesses. README makes the 24/8/4/6 distinction runnable. The five authorized source paths cover the stated assignment with no silent scope drop. No new finding requires an arc-plan structural change. Exact integrated-tree identity, real mt-rs catalogue composition and fresh arc review remain at their recorded higher-scale gates; this slice verdict does not close them. Arc02 and publication remain outside this assignment.
