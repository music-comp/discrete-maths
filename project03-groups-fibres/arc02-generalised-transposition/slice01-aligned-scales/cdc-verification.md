# Arc02 Slice01 independent verification

Sol, assigned independent CDC reviewer, 27 December 2026. Reviewed candidate `e1fee0fc3559f1e62af88a8842e66174b1624f3b`, tree `8f7a88baba44b29c9d4386e8e713c76919fd6480`, against baseline `0a452fe4766fbbfa397cf54ee17af9196806f51b` and planning assignment at `abb8622`. Candidate remained clean on `release/0.2.x` before and after checks. All writes were confined to the private Sol directory; no source repairs, commits or remote actions.

**Verdict:** no blocking finding. Recommend acceptance with the coordinator's separately reproduced distribution matrix attached. This review does not replace the fresh arc-composition gate.

| Row | Sol verdict and independently observed evidence |
|---|---|
| S1 | PASS. Exact typed errors for empty collection, invalid signed origin, nonmember, period-before-size incompatibility and empty-voice compatibility checks. Exhaustive singleton and signed-register inputs; canonical duplicate reduction retained. |
| S2 | PASS. Independent coordinate-scanning oracle checked 927,996 aligned maps across every equal-cardinality nonempty subset pair for periods 1 through 6. A separate whole-turn plus present-residue-gap oracle and singleton affine formula checked 2,825 extreme cases, including both i64 endpoints/offsets, u32::MAX sparse periods, cancellation, overflow and carries beyond i64. |
| S3 | PASS. Aligned walking expectations, inverse and composition through the same intermediate origin, additive carries, and independent source/target origin shifts by one period. |
| S4 | PASS. Ordered repeated voices, separate signed carries, exact first failing index, input/output inclusive bounds, singleton intervals, invalid intervals before iteration, overflow in both directions, and unchanged caller input on failure. Probe includes 19 generic negative cases and 21 typed assertions. |
| S5 | PASS. Translation and reflection of both anchored collections across seams, direction reversal, existing neighbour-displacement agreement, four-player C stack, repeated parts and midpoint case. The probe reports 14,546 grouped law cases. |
| S6 | PASS for Sol's independent public-client/example/CI checks. All 22 README Rust examples executed through an external Cargo library on both compilers; six committed release transposition tests passed on stable; warning-denied client docs passed. Inspected the complete additive public re-export and CI release-target change. Full source/package matrices and packaged clients are separately owned and reproduced by the coordinator and fresh arc reviewer; their execution was not personally reproduced in this slice review. |

Both final probe runs passed on `rustc 1.101.0 (4fe83d837 2026-12-22)` and `rustc 1.91.0 (f8297e351 2025-10-28)`. All five changed files were inspected in full, including implementation, tests, README additions, public re-export and CI change. The i128 arithmetic bound, immutable borrowed representation, typed errors, validation order and atomic collection were reviewed directly. No new dependency or change to existing traversal behavior was found.

## Replay

The private Cargo manifest depends on the pinned candidate by path. `independent.rs` contains the retained Rust probe; `readme.rs` includes the candidate README as Cargo doctests. Run from the Sol directory with a private target:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current CARGO_TARGET_DIR=/private/tmp/dm02.Z3J7pUR0/sol/target-stable cargo run --offline --locked --release
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup CARGO_TARGET_DIR=/private/tmp/dm02.Z3J7pUR0/sol/target-msrv cargo +1.91.0 run --offline --locked --release
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current CARGO_TARGET_DIR=/private/tmp/dm02.Z3J7pUR0/sol/target-stable cargo test --offline --locked --doc
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup CARGO_TARGET_DIR=/private/tmp/dm02.Z3J7pUR0/sol/target-readme-msrv cargo +1.91.0 test --offline --locked --doc
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current CARGO_TARGET_DIR=/private/tmp/dm02.Z3J7pUR0/sol/target-stable RUSTDOCFLAGS='-D warnings' cargo doc --offline --locked --no-deps
```

The committed test reproduction ran from the candidate with `CARGO_TARGET_DIR=/private/tmp/dm02.Z3J7pUR0/sol/target-candidate-stable` and `cargo test --offline --locked --release --test transposition`. Reviewer Rust artifacts passed `rustfmt --edition 2024 --check`.
