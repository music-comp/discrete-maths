# CC · Slice01 · Proposed completion

Candidate `e1fee0fc3559f1e62af88a8842e66174b1624f3b`, tree `8f7a88baba44b29c9d4386e8e713c76919fd6480`. Parent `0a452fe4766fbbfa397cf54ee17af9196806f51b`. The remote-free release/0.2.x clone is clean.

| Check | CC evidence |
|---|---|
| S1 | `domains_and_validation` checks empty and invalid origins, signed origins, deduplication, singleton, incompatible periods and sizes, and validation precedence. |
| S2 | `small_domain_walks` compares all nonempty subsets through period eight against coordinate-by-coordinate walking in both directions. `extreme_sparse_and_cancellation` covers period one, maximum u32 period, extreme origins and offsets, and overflow. |
| S3 | `alignment_inverse_composition_and_register` checks inverse, additive composition, carry composition and target-origin octave shifts. |
| S4 | `ordered_voices_and_bounds` checks unsorted repeated voices, separate carries, first indexed errors, both MIDI boundaries and overflow. Domain tests include reversed and exhausted bounds on empty inputs. |
| S5 | `musical_and_equivariance_laws` checks translation, reflection, neighbours, the C stack, four steps and the midpoint. README examples cover both alignments and the period-eight seam. |
| S6 | Stable 1.101.0 passed formatting, locked all-target all-feature Clippy with warnings denied, locked all-feature tests, release transposition tests, warning-denied documentation and `git diff --check`. CI includes the new release test. Independent compiler and package matrices remain for review. |

The borrowed scale stores the validated origin rank. Wide Euclidean rank arithmetic computes destinations and carries without walking degrees. Voice mapping checks compatibility and bounds before examining each voice and returns no partial result.

Changed only `src/traversal.rs`, `src/traversal/transposition.rs`, `tests/transposition.rs`, `README.md` and `.github/workflows/ci.yml`. No version or dependency changes. The first Clippy run flagged literal reversed ranges in tests. Constructing those ranges explicitly resolved the lint and the full check passed.

The existing cyclic collection and neighbour contracts served the implementation well. The geometry distinction is documented alongside the new scale. No unresolved design conflicts or additional scope requests arose. This is a proposed handoff for independent review.

## Coordinator integration and bubble-up to the arc

The [initial assignment](cc-prompt.md) was integrated by local fast-forward on release/0.2.x. Commit and tree equal the candidate above. The S2 short name in the implementer report refers to the test named `small_domain_walks_and_carries`. The new operation evaluates endpoints directly on the supplied collection. Existing geometry traces continue to derive the collection from the voices. Both remain available. No scope correction or additional implementation slice is needed.

The [reproduction guide](artifacts/README.md) inventories the coordinator’s matrix.rs, catalogue.rs, study.rs and two-ways-home.mid plus the slice reviewer’s independent.rs. The slice close commit contains this report, the child ledger, review and retrospective, these artifacts and the arc plan update. Independent composition is a separate arc gate.

The [fresh arc-level probe](artifacts/arc-probe.rs) also lives beside the slice checks. It tests composition on period eight independently of the 12-tone catalogue. Sol's final walking check counted 927,996 maps. The coordinator reproduced that check on both unpacked distributions alongside the separate music client. The total was unchanged after the reviewer corrected two descriptive negative-test counts.

The coordinator accepts S1–S6 at the stated tree on the [independent slice evidence](cdc-verification.md) and the [complete package and distribution checks](artifacts/README.md). The [retrospective](cdc-retrospective.md) carries forward the sparse-domain testing lesson.
