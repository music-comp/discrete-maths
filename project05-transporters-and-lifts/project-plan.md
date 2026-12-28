---
project: project05-transporters-and-lifts
version: '1.9'
status: closed
depends-on: ["project03-groups-fibres"]
blocks: []
related: ["music-comp/mt-rs project11-musical-transport", "project04-acoustics", "music-comp-discrete-maths 0.2.0"]
---

# Project05 · Transporters and integer lifts

[Project ledger](ledger.md) · [Original requests](../project01-extract-general-maths/backlog.md#next-project--musical-transport) · [Project03 design](../project03-groups-fibres/project-plan.md) · [mt-rs Project11](https://github.com/music-comp/mt-rs/blob/321e9d4c34873726834cad12badfd6622bf381a6/project11-musical-transport/project-plan.md)

**Closed 28 December 2026 · Target release 0.2.0.** [Arc01](arc01-integer-lifts/closing-report.md) is accepted locally at `6c1e5e8`. Listen to [One Floor Higher](arc01-integer-lifts/artifacts/README.md). [Arc02](arc02-transporters/closing-report.md) is accepted locally at `a17134e`. Listen to [Eight Ways Across](arc02-transporters/artifacts/README.md). [Arc03](arc03-registered-returns/closing-report.md) is accepted locally at `5b3152b`. [Compare both ascents](arc03-registered-returns/artifacts/README.md). All three delivery arcs have passed local review. [Technical review](closing-report.md) covers TL01–16. Duncan’s [formal acceptance](closing-report.md#formal-acceptance) completes TL17. The [D3 comparison](closing-report.md#periodic-arithmetic) supports retaining the two existing operations.

## How far did the players go?

Play no laps of [*Four Returns*](../artifacts/four-returns/README.md) and the four players stay on C3 G3 D4 A4. Play four laps and they end on C4 G4 D5 A5. Both journeys give the identity permutation on the selected finite ranks. A composer asking to repeat the opening in its original register needs to know which journey took place.

There is a second ambiguity even before the first note sounds. The identity and the reflection `I₉(x) = 9 − x mod 12` both preserve {0,2,7,9}. Only the latter reverses the traversal C G D A. A single witness hides a musically useful choice.

These give the library two questions. **Which group elements carry x to y?** And **what happens to a signed integer coordinate when we carry a state along a specified path?** A transporter answers the first. A lifted connection answers the second. Different paths can induce the same group element, even when their integer displacements differ.

## Roadmap

| Arc | Usable result in the Rust crate | Prerequisites and handoff |
|---|---|---|
| 01 · Carry the missing octave | DM-08. A checked integer lift of an existing finite connection. A public client can apply a directed step, compose and reverse maps, follow a walk and inspect both the rank and displacement at each step. Ship the two-rank triangle example. | First usable increment and highest priority. Uses Project03’s graph, projection, permutations and connection. Supplies the registered rule for Project11 Arc04. |
| 02 · Find every symmetry | DM-07. A complete checked transporter query on a finite action. Ship the three pairings example and a case with no witness. | Uses Project03’s group module directly. Independent of Arc01 and available for separate review. Supplies Project11 Arc01. |
| 03 · Compare and find registered returns | DM-08 with DM-07. Compare arrivals, change local representatives and frames, and use the same registered step in bounded search. Ship an example that distinguishes zero from four laps and demonstrates the limits of a finite witness. | Uses Arc01 for the lifted path, Arc02 for the full finite answer, and Project03’s cycle basis, holonomy and search. Supplies Project11 Arcs04–06. |

Every arc includes public documentation, negative cases, a runnable example, tests of the unpacked crate and a handoff naming the reviewed source. Only open detailed plans and assignments near the relevant work. The algebra below defines the observable behaviour. Decide final Rust names, borrowing and error types in the owning arc.

## Integer lifts

Start from a validated [Connection](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/src/transport.rs). For each directed edge `e : x → y`, the finite permutation `pₑ` maps a source rank i to a target rank. Attach one signed integer `cₑ(i)` to each **source** rank. Given coordinate k, the lifted step is

```text
Lₑ(i,k) = (pₑ(i), k + cₑ(i))
```

The provider owns these laws and the checked fold over ordered edges. The consumer chooses the unit, admissible states, representatives and physical interpretation. In the OTH example a unit means one common octave for all four voices. Continue to distinguish global state IDs from local ranks. Use the existing projection order even for interleaved IDs.

- **Composition.** On e followed by f, the permutation is `p_f ∘ pₑ` and the displacement is `cₑ(i) + c_f(pₑ(i))`. The identity has zero offsets. The reversed edge has offset `−cₑ(i)` at rank `pₑ(i)`. Validate both directions against the same connection.
- **Domain.** Require complete, unique directed coverage, matching arities and inverse data. Honour empty fibres and different sizes across disconnected components admitted by the finite connection. Keep errors for a missing edge, invalid rank, malformed input and arithmetic overflow distinguishable. Document widths, evaluation order and representable domains. Check negation, including the most negative integer. No wrapping, saturation or partial success.
- **Walk.** Support both the map of a whole path and the trace of one starting state. Forgetting the integer must reproduce the original finite operation. A net shift of zero does not certify that every intermediate state fits a caller’s register bounds.
- **Minimal example.** On a triangle give the two tree edges identity maps and zero shifts. On the closing edge exchange two ranks with offsets [0,1] and use the checked reverse in the other direction. Twice round fixes each rank and raises k by one. A constant integer shift per edge would make this two-lap displacement even. This example needs neither a self-loop nor a music catalogue.

## Complete transporters

For a left action, return every acting element in `{g ∈ G : g·x = y}` in the existing group order. Validate both points before enumeration. A valid unreachable target gives an empty answer. The diagonal agrees with the stabiliser. If w is any witness, the answer is both `w Stab(x)` and `Stab(y) w`. Use rightmost-first composition.

Prefer a borrowing iterator or equally small public query over the validated [FiniteAction](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/src/group.rs) tables. Preserve `witness` and its first answer. Distinct elements can have identical induced maps. Avoid deduplicating them or enumerating a fresh group per query. Check the existing `group().elements()`, `induced` and `apply` composition before introducing storage. An alternative using only existing methods must deliver the same checked contract and a packaged example. Record that API decision with the consumer.

## Comparing and searching

For paths A and B with the same source and destination, compare arrivals at the destination by `L_A ∘ L_B⁻¹`. Apply it to the actual B arrival to recover A. Reject mismatched endpoints. Test a noncommuting example because rotations alone cannot expose a reversed product.

Changing the chosen representative at x by `bₓ(i)` periods changes the coordinate to `k − bₓ(i)`. The new edge shift is `cₑ(i) + bₓ(i) − bᵧ(pₑ(i))`. Separately, relabelling ranks by `gₓ` carries the permutation to `gᵧ ∘ pₑ ∘ gₓ⁻¹` and reindexes the offsets by the source relabelling. Reconstruct the same physical endpoint after either change. Only claim cancellation of the representative shifts for a return that fixes the starting rank. A closed base walk alone can end at a different rank.

Keep finite holonomy enumeration finite. Apply Arc02 to the induced action of the finite return group on ranks. Use Arc01 to distinguish different registered realisations of the same finite witness. Resolve an actual route with the existing [bounded lifted search](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/src/transport/search.rs), using the complete state and integer payload. Reuse petgraph traversal. No second queue or group closure over unbounded translations.

The current `shortest_lift_by` callback returns `Option`. A blocked move and an arithmetic error have different meanings. Prefer an existing composition with a proven representable intermediate range. If that cannot cover the promised domain, provide a checked fallible adapter while retaining the old API. Verify that an overflowing transition can never be reported as proven unreachability. Require a discovery budget even when the admissible set may be infinite.

### The musical handoff

Use the computed arrival comparison in [The Borrowed Step](https://github.com/music-comp/mt-rs/blob/321e9d4c34873726834cad12badfd6622bf381a6/project11-musical-transport/project-plan.md#the-borrowed-step). Let A traverse the first six base edges of the recorded lap. Let B start at the opening and follow the last six backwards. Both arrive over the same chord. Retracing B restores the opening. At B’s midpoint apply the comparison before retracing. The result must be the same registered successor as A followed by the reverse of B. Compare it to a direct scalar step in the destination collection. This checks the orientation of comparison and gives the consumer a concrete musical example. Scoring the new quartet remains Project11’s work.

## DM-09 and acoustics

[Project04 D3](../project04-acoustics/project-plan.md#d3--arbitrarily-spaced-periodic-collections) owns nearest-point selection for periodic tuning. Project03’s `PeriodicScale` moves exact registered members. At D3 review, compare the two actual implementations of signed index decomposition and reconstruction, including origin and carry conventions. Reuse standard Euclidean division where sufficient. Share a checked primitive only if the same law and failure semantics are duplicated by two real callers. Keep frequency, tie and rounding policies separate.

Project05’s coordinator owns the disposition with the Project04 coordinator. If D3 is ready, cite both call sites and record reuse, a justified no-op, or a scoped addition with tests and an agreed owner. If D3 is unavailable at project review, record a deferral to Project04’s D3 review with that precise trigger in the backlog and ledger. A material addition requires a dated scope decision. DM-09 neither holds up the 0.2.0 handoff nor requires closing the standing acoustics project.

## Acceptance and release boundary

Use the [ledger](ledger.md) against one reviewed candidate. A fresh external Rust client must compose the public operations from an unpacked crate. Derive the eight-state maps from the [supplied seeds and score](https://github.com/music-comp/discrete-maths/tree/9c5ac78a19640b1cc5a3d558245a2349b178c81c/examples/four_returns). Compare with the [independent arithmetic probe](../artifacts/check-musical-transport.rs) and direct physical playback. Retain existing outputs, examples, licence and credit. The crate must remain usable without mt-rs or a planning checkout. Keep general APIs free of OTH vocabulary, pitch labels, MIDI bounds and tuning policy. There is no request to generate all paths, classify arbitrary infinite groups or implement the mt-rs facade here.

The accepted baseline is `9c5ac78a19640b1cc5a3d558245a2349b178c81c` on `release/0.2.x`. Its manifest still declares 0.1.0. At kickoff recheck source tips, worktrees and branch ownership. Coordinate exports, documentation, workflow test lists and package inputs with acoustics. Recheck the combined revision whenever those changes land. Use Rust-only custom tooling. Verify the current compiler floor (1.91.0) and stable. Record the source commit, tree, archive digest, toolchains and consumer mapping for [Project11’s ledger](https://github.com/music-comp/mt-rs/blob/321e9d4c34873726834cad12badfd6622bf381a6/project11-musical-transport/ledger.md). Local package results, hosted CI, registry publication and mt-rs adoption are separate decisions.

## Authority and status

Duncan confirmed `.worktrees/planning/project05-transporters-and-lifts/` on the existing `planning` branch. Duncan authorised [Arc01’s recorded assignments](arc01-integer-lifts/arc-plan.md#authority) through its local close only, on release/0.2.x, under the same OpenAI Codex Autonomous Mode configuration. Duncan subsequently authorised the Arc01 push and [Arc02’s assignments](arc02-transporters/arc-plan.md#authority) through local Arc02 closure on release/0.2.x. Duncan then authorised the Arc02 push and [Arc03 assignments](arc03-registered-returns/arc-plan.md#authority) through local arc closure. Duncan authorised the Arc03 push and [Project05-wide Autonomous Mode](artifacts/acceptance/assignment.md) through local technical review. After independent verification, Duncan accepted Project05 and authorised the closeout commit and push to `planning`. Publication remains a separate decision. The coordinating chat owns project direction and the first handoff for each arc with Duncan. Under the default two-contributor workflow CDC prepares slices and independently reviews CC’s implementation. Carry design questions both ways and return material contract or scope changes to Duncan before proceeding.

Retain sibling ledgers, slice evidence under `artifacts/`, attributed `cdc-verification.md`, `cdc-retrospective.md` and `closing-report.md` at the appropriate scale. At project review reconcile all child decisions and obtain fresh independent reproduction and Duncan’s explicit acceptance. Mark the requests in the backlog only after recording their dispositions.

## Version History

- **1.0 · 28 December 2026** — Assign DM-07 and DM-08 to three usable increments for 0.2.0. Record the conditional DM-09 decision and the Project11 handoff.
- **1.1 · 28 December 2026** — Start [Arc01](arc01-integer-lifts/arc-plan.md) at `9c5ac78` after publishing the initial plan at `2015059`.
- **1.2 · 28 December 2026** — [Arc01’s composition check](arc01-integer-lifts/closing-report.md#composition) confirms that the integer lift reproduces the registered music. Keep the selected coordinate for Arc03 search. The roadmap and release boundary are unchanged.
- **1.3 · 28 December 2026** — [CI passed](https://github.com/music-comp/discrete-maths/actions/runs/52351410847) at `6c1e5e8` on both configured compilers. Start Arc02 after confirming GitHub planning `3e88179`.
- **1.4 · 28 December 2026** — [Arc02](arc02-transporters/closing-report.md#provider-handoff) supplies DM-07 for Project11. Distinguish group order from musical presentation. Keep registered comparison and search in Arc03.
- **1.5 · 28 December 2026** — Open Arc03 after [CI passed](https://github.com/music-comp/discrete-maths/actions/runs/52354138385) at `a17134e` and GitHub planning reached `67705ac`.
- **1.6 · 28 December 2026** — [Arc03](arc03-registered-returns/closing-report.md#provider-handoff) completes the DM-08 provider operations. Keep TL14 and the assembled project decision open.
- **1.7 · 28 December 2026** — Begin local acceptance at `5b3152b` after [both hosted jobs passed](https://github.com/music-comp/discrete-maths/actions/runs/52359243298). Review all three increments together and reconcile D3.
- **1.8 · 28 December 2026** — Reconcile Arcs01–03 on the same packaged revision. Retain existing Euclidean operations after D3 inspection and record the combined-release recheck. No change to delivery scope.
- **1.9 · 28 December 2026** — Close Project05 after Duncan accepted the combined results of Arcs01–03 at `5b3152b`. All 17 criteria are complete. The release boundary is unchanged.
