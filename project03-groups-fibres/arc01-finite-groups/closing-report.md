# Arc01 · Finite groups and actions

## Delivered capability

[Slice01](slice01-actions/closing-report.md) supplies the whole increment at `0a452fe4766fbbfa397cf54ee17af9196806f51b` on local `release/0.2.x`. The crate now validates permutations and finite actions, bounds enumeration of a generated group and answers orbit, stabiliser, kernel, image and witness queries. [Slice verification](slice01-actions/cdc-verification.md) · [Slice retrospective](slice01-actions/cdc-retrospective.md) · [Arc history](arc-plan.md#version-history).

## Composition and row walk

- **A1** — One planned slice, one integrated. All six [child rows](slice01-actions/ledger.md) have independent checks. The checked source and canonical branch share tree `3178e574a12514f44788735e4b33395b733f14e7`. The change touches only the group module and its export, group tests, README and CI.
- **A2** — The [external Rust client](slice01-actions/artifacts/catalogue.rs) asks mt-rs 0.8.0 for the actual 228 chords. It recovers all 14 orbits and agrees on 5,472 images and 51,984 ordered witness queries. For C G D A, scalar succession and exchanging D with A generate exactly the eight elements stabilising C–G / D–A. Their orders are four and two, and conjugating the first by the second inverts it. The pitch-class inversion I₉ reverses all four slots. This slot permutation lies in the four-element kernel on pairings. Six distinct maps of the three pairings remain.
- **A3** — [Reproduction and limitations](slice01-actions/artifacts/README.md). On 1.91.0 and 1.101.0 the two profiles, docs, 19 README checks from the unpacked crate, format, Clippy, package and independent client pass. The separate temporary mt-rs substitution passed 1,131 workspace tests. No version bump or remote release action. The package still declares 0.1.0. CI covers the new branch on a future push.
- **A4** — Initial review improved rejection of impossible degrees and clarified the two meanings of transposition. The README check now lets Cargo resolve dependency paths. All are covered by the final checks. No acceptance criterion was dropped or deferred.

## Bubble-up to the project

The first capability in the [roadmap](../project-plan.md) is available locally. The nonfaithful pairing action demonstrates why later fibre coordinates must preserve the acting elements. The enumeration limit counts distinct group elements. It does not cap the storage for each permutation or the quadratic number of product checks. Arc02 can use degree arithmetic directly without enumerating a permutation group. No change to the remaining five capabilities. Retain GF01 and GF02 for replay on the eventual combined candidate. Project acceptance remains open.

## Independent gate

**Accepted locally, 27 December 2026.** A fresh GPT-6.1 Sol High context [verified all four rows](cdc-verification.md) against the integrated branch and slice close `32788eb`. The [fresh probe](slice01-actions/artifacts/arc-probe.rs) represents each pairing as a fixed-point-free involution. Of the 51,984 ordered chord pairs, 4,392 including self-pairs have a witness. Applying each to the original pitch classes reproduces the target. Both full package matrices and an isolated downstream run with the unpacked candidate passed. See the [retrospective](cdc-retrospective.md) for the count clarification and future checks. No unresolved findings. The local Arc01 authority ends here.
