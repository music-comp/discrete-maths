# Luna · Arc03 Slice01 implementation return

## Intake

Read the issued [assignment](cc-prompt.md), its sibling plan and ledger, parent plans and ledgers, planning and source AGENTS, DM-08, Arc01/02 retrospectives, source manifest and CI. At source a17134e, finite compare composes A after inverse B, finite reframe uses old-to-new frames, and integer walk and step check different arithmetic domains. Existing search interns complete states in a petgraph BFS view. Read the transport implementation and existing integer/search tests and README. Applied collaboration-framework and rust-guidelines. Proposed signatures and validation order were sent to Sol and the coordinator before implementation.

## Proposed closure

| Row | Evidence | Disposition |
|---|---|---|
| S1 | integer_lifts comparison_uses_actual_second_arrival | Proposed done. Noncommuting maps, offsets, reverse comparison, mismatch and malformed paths. |
| S2 | integer_lifts rebase_and_reframe_reconstruct_every_step and rebase_widens_before_narrowing_and_checks_all_vertices | Proposed done. Mixed frames and shifts, per-step reconstruction, empty fibres, shape checks and widened arithmetic. |
| S3 | Same reconstruction tests and README four-rank triangle | Proposed done. Rank-fixing cancellation and rank-changing counterexample, conjugation and zero/four laps. |
| S4 | search registered_search_matches_explicit_distance_matrix | Proposed done. Independent Floyd–Warshall distances across 30 complete states, with and without a direction gate. |
| S5 | search registered_search_failure_precedence_and_early_exit | Proposed done. Endpoint order, limit, zero path, blocked steps, overflow, other rank and early goal. |
| S6 | README example, rustdoc, toolchain checks below | Proposed done for implementation checks. Coordinator and independent reviewer own packaged verification. |

## Checks

Stable 1.101.0 and 1.91.0 each passed cargo fmt --all -- --check, cargo clippy --locked --all-targets --all-features -- -D warnings, targeted integer_lifts and search tests in debug and release, cargo test --locked --doc (34 tests), and RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features. Stable rustdoc --test README.md with the built library and dependency artifacts passed all 30 examples. Initial standalone README invocation omitted Cargo's actual dependency output paths. Repeating with the copied Rust library artifacts succeeded.

## Inventory and limits

Changed src/transport.rs, src/transport/integer.rs, src/transport/search.rs, tests/integer_lifts.rs, tests/search.rs and README.md. Existing finite APIs and connection borrowing retained. No dependency, feature, version, score or workflow changes. Coordinator owns Git and integration; candidate reported as 5b3152b. Arithmetic is checked i64 except the i128 rebase expression before narrowing. Search may return overflow before a later candidate could reach the goal, in specified neighbour order. A budget error leaves reachability undecided.

## Bubble-up

TL08–09 and TL12 have implementation evidence. The README supplies the small finite-witness distinction for TL11. The coordinator owns the full catalogue and musical replay for TL10–11, and independent packaged checks for TL13 and TL15. No claim of independent acceptance or project closure. TL14 and TL16–17 remain with project review. No unresolved implementation issue known.

[Slice CDC verification](cdc-verification.md) · [Slice CDC retrospective](cdc-retrospective.md) · [Slice artifacts](artifacts/README.md)

## Coordinator’s reconciliation

[Assignment](cc-prompt.md) issued at `bfa0001`. [Ledger](ledger.md) S1–S6 closed after Sol’s independent decision and the [two-compiler replay](artifacts/README.md). Implementation at `5b3152b6b2e8106d32ba92b1be94a692fd15cd41` on release/0.2.x was reviewed without a production correction round. A preliminary compile caught a callback destructuring mismatch during editing, fixed before commit. A separate Rust 1.91 type-inference failure affected two closures in the review client. Explicit i64 types at planning `3875abc` passed in both profiles on both compilers. The failure log and passing replacements are retained.

The slice inventory covers the README, driver, literal oracle, catalogue replay, scoring module, six passing logs and the initial inference log under artifacts. The [arc listening guide](../artifacts/README.md) links the two MIDI files. All six rows and the sole assignment are accounted for. No silent omission or deferral. The independent arc gate checks assembly on the actual catalogue.
