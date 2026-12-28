# Project05 · Transporters and integer lifts

28 December 2026 · [Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Reproduction and music](artifacts/acceptance/README.md)

## Decision

**Project05 accepted and closed on 28 December 2026.** The [independent reviewer](cdc-verification.md) accepted TL01–16 at `5b3152b6b2e8106d32ba92b1be94a692fd15cd41` on release/0.2.x. [GitHub CI](https://github.com/music-comp/discrete-maths/actions/runs/52359243298) passed stable and Rust 1.91.0. Planning `8712b931b6b806756e7cd6e0a205c4837ceab309` was pushed alongside it. [Duncan’s formal acceptance](#formal-acceptance) completes TL17.

The same finite identity can describe staying still and climbing an octave. A caller can now ask for every symmetry connecting two states, choose a concrete path and recover the full registered motion. In [Counterflight](artifacts/acceptance/Counterflight.mid), two different shortest paths give the winds and strings a way to trade registers without ever playing the same four pitches together at an arrival.

## Provider decisions

All three arcs delivered their planned slice. The [project-wide run](artifacts/acceptance/README.md) repeated the checks on one package source. The [new external client](artifacts/acceptance/composition.rs) also composes the operations on a small graph without any musical data. Each child ledger has five decisions supported by six slice decisions. Scope, dependencies and public compatibility remain as planned.

| Request and child evidence | Decision on the assembled tree | Project11 handoff |
|---|---|---|
| DM-08 · [Arc01](arc01-integer-lifts/closing-report.md) · [ledger](arc01-integer-lifts/ledger.md) · `6c1e5e8` | Accept checked integer maps, inverse indexing, projection and registered replay. Arithmetic is bounded. A trace may fail even when a net displacement fits. | MT11-07–09 use registered edges and traces. |
| DM-07 · [Arc02](arc02-transporters/closing-report.md) · [ledger](arc02-transporters/ledger.md) · `a17134e` | Accept complete acting elements in group order. Several can have the same induced map. The original single-witness result is preserved. | MT11-01–03 own musical presentation and traversal. MT11-10 uses the finite return action. |
| DM-08 · [Arc03](arc03-registered-returns/closing-report.md) · [ledger](arc03-registered-returns/ledger.md) · `5b3152b` | Accept destination comparison, coordinate changes and bounded search through the existing petgraph BFS. Both arrivals and their two retracings match literal playback. | MT11-07–12 own musical frames, motion rules, ranges and composition. MT11-13 owns scoring The Borrowed Step. |
| DM-09 · [Project04 checkpoint](../project04-acoustics/arc03-explicit-periodic-grids/closing-report.md) | Keep existing operations. No additional abstraction required. | MT11-04–05 and MT11-14 keep the domains separate. |

The Arc03 Rust 1.91 correction affected a test client. In this review CDC requested precise failure checks and a four-lap control. The coordinator requested an explicit connection between the acting witness and the registered search. CC supplied both in the acceptance client. No production correction or dropped request. The [CDC review](artifacts/acceptance/sol-review.md) and fresh project verification distinguish contributor evidence from the final recommendation.

## Periodic arithmetic

The [D3 record](../project04-acoustics/arc03-explicit-periodic-grids/slice01-explicit-periodic-grids/closing-report.md) at planning `cf10a5179a2c1ec602ae88cc6713a40afc820c9a` agrees with the [cross-check](artifacts/acceptance/d3-check.rs). Both use Euclidean quotient and remainder. Their checked operations differ.

- [PeriodicScale](https://github.com/music-comp/discrete-maths/blob/5b3152b6b2e8106d32ba92b1be94a692fd15cd41/src/traversal/transposition.rs) checks exact membership, aligns source and target origins and computes in i128 before returning an i64 coordinate. Moving from −3 to 0 across the seam gives carry +1.
- [PeriodicGrid](https://github.com/music-comp/discrete-maths/blob/7b48ba9fde71018741b0deab995296160a6f10f1/src/logarithmic.rs) decomposes a flattened index from a fixed anchor. A 100 Hz anchor is in period 0. Realisation and nearest selection can encounter unrepresentable frequencies or a collapsed ordering.

The five signed controls at size four, changed origins, invalid domains and integer and floating-point limits support the no-op. Reopen DM-09 if a second caller duplicates the same checked reconstruction, origin convention and errors.

## Release boundary

The [package record](artifacts/acceptance/README.md#distribution) includes digests and the 1,131-test mt-rs 0.8.0 control. No combined acoustics and Project05 release exists in this review. Repeat distribution, acoustics examples and downstream checks on the eventual combined revision and again verify the actual 0.2.0 package identity. [Project11](https://github.com/music-comp/mt-rs/blob/321e9d4c34873726834cad12badfd6622bf381a6/project11-musical-transport/ledger.md) retains consumer acceptance including MT11-14–17. MT11-06 retains musical voicing selection and MT11-18 remains Duncan’s separate consumer decision. The manifest here is still 0.1.0. No release, tag, publication or migration decision follows from this review.

## Formal acceptance

On 28 December 2026 Duncan McGreggor accepted Project05 in the coordinating conversation.

> 1000% YES!! :-D I formally accept Project05!

This completes all 17 [project criteria](ledger.md) for the candidate above. The [independent review](cdc-verification.md) and [acceptance evidence](artifacts/acceptance/README.md) at planning `e7b5f64` preserve the technical decision that preceded Duncan’s approval.

Duncan authorised the closeout commit and the push of `planning`. The combined acoustics checks, version change, publication and mt-rs migration remain separate. [DM-10](../project01-extract-general-maths/backlog.md#dm-10--simplify-two-readme-examples) tracks the optional README cleanup.
