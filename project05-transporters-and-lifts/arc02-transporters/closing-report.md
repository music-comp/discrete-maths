# Arc02 · Find every symmetry

**Accepted locally · 28 December 2026** · [Ledger](ledger.md) · [Arc verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Eight Ways Across](artifacts/README.md)

At `a17134e00fb9541e9b764e50a967cb34a250bb87` on `release/0.2.x`, callers can enumerate every acting permutation carrying one point to another. In [the quartet](artifacts/Eight-Ways-Across.mid) the eight distinct ways to obtain C–D / G–A become eight variations.

## Composition and scope

- **A1.** [Slice01](slice01-transporters/closing-report.md) is the sole planned slice. The [independent slice decision](slice01-transporters/cdc-verification.md) covers all six rows. No corrective assignment, deferral or omission.
- **A2.** The [small-action oracle](slice01-transporters/artifacts/oracle.rs) independently constructs group order, checks all nine pairing queries and repeats with reversed generators. The 24 relabellings act by six induced maps with a kernel of order four. Each pair has eight witnesses. Both cosets agree for every witness. Reversing the multiplication side fails on 48 of the 72 cases. A separate natural S₃ action, disconnected points and an empty carrier test product order and validation.
- **A3.** The [catalogue client](slice01-transporters/artifacts/eight.rs) generates T/I from two reflections and reads the packaged Four Returns sets. For all 51,984 ordered pairs it checks the whole ordered list against arithmetic. Across 14 orbits, 47,592 pairs have no witness, 3,456 have one, 864 have two and 72 have four. The resulting 5,472 witnesses include T₀ and I₉ for the opening. The latter reverses its traversal. The score explicitly uses those results.
- **A4.** [Compiler and distribution checks](slice01-transporters/artifacts/README.md) cover both toolchains, source and package behaviour, README, external clients, registered Arc01 returns and a disposable mt-rs compatibility control. Only src/group.rs, tests/groups.rs and README.md changed. The groups target was already in release CI.
- **A5.** [Plan history](arc-plan.md#version-history) records no scope drift. The handoff below accounts for DM-07 and all subsequent obligations.

## Provider handoff

For Project11 MT11-01–03 use `FiniteAction::transporters(from, to)?` to borrow every matching `&Permutation` in the action’s group order. The formation of the musical action, identification of the connector D–A and spelling are consumer work. For the slot action retain the actual relabellings. For T/I apply each pitch map to the entered traversal before reducing it to a set. The order in which generators are supplied can change enumeration order. The score deliberately orders its eight witnesses separately.

A caller could already scan elements, look up each induced map and check both points. Access to the aligned private tables saves the repeated group lookup and centralises validation. Point errors are eager, source first. A valid unreachable pair returns an empty iterator. Exhaustion takes O(|G|) time and constant extra space. Existing `witness` takes only the first match. The diagonal agrees with `stabilizer`. This supplies the requested checked API without changing the consumer plan.

## Bubble-up to Project05

DM-07 is implemented and verified locally. Recheck TL05–07 against the final candidate. No requested capability was dropped. Arc03 can use the complete acting elements of a finite return group. A witness alone cannot identify the registered walk. Comparison, changes of coordinates and bounded search stay in Arc03 under DM-08. Project04’s D3 slice at planning `b30049b6f613d2995a49b55b75f7a004e1a9f61c` reports a DM-09 no-op in `project04-acoustics/arc03-explicit-periodic-grids/slice01-explicit-periodic-grids/closing-report.md`, row S4 and its technical note. The two operations share Euclidean arithmetic but have distinct origins and coordinate semantics. Reconcile that finding at TL14 during project review. No shared abstraction was added in this arc. Rerun the consumer and package checks after integration. Project-wide acceptance, version changes, registry publication, hosting and mt-rs adoption remain separate decisions.
