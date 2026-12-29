---
project: project06-rhythm
version: '1.0'
status: planned
depends-on: ["music-comp-discrete-maths 0.2.0"]
blocks: []
related: ["project01-extract-general-maths", "project03-groups-fibres", "project04-acoustics", "project05-transporters-and-lifts", "music-comp/mt-rs Project08"]
---

# Project06 · Rhythm and Musical Time

[Acceptance ledger](ledger.md) · [DM-05](../project01-extract-general-maths/backlog.md#dm-05--historical-rhythm-calculations) · [MT-05](https://github.com/music-comp/mt-rs/blob/6d794dce5479be532f79969ab0c3b6b5c5564436/project08-discrete-maths-migration/backlog.md#mt-05--historical-timing-scope)

**Proposed roadmap · 29 December 2026.** Duncan commissioned the plan and selected `project06-rhythm`. All four arcs await approval and detailed planning. The historical timing requirements are confirmed. The mathematical contracts, musical study and scope beyond those requirements are recommendations for review.

## Where We Meet

Play E3–B3 with the left hand and C4–G4 with the right. Give each attack a short, even articulation. Count six eighth notes to the bar. In the second bar, keep the left hand going and delay the right hand by one eighth. Try the two bars at one tempo before adding the tempo change.

| Part | Bar 1 · quarter = 90 | Bar 2 · quarter = 120 |
|---|---|---|
| E3–B3 | `X . X . X .` | `X . X . X .` |
| C4–G4 | `X . . X . .` | `. X . . X .` |
| Together | `X . . . . .` | `. . . . X .` |

Each part keeps its own spacing within the bar. The shared attack moves from the first eighth to the fifth. The right hand takes a longer gap across the bar line to make that happen. What changes in the harmony when the four pitches arrive together late in the bar?

This new study borrows the dyads from Duncan’s sextet. It gives a client a question to answer before choosing a clock or file format. **Where do the two parts meet, and how much time elapses before they do?**

## Outcome and boundaries

A Rust client can express exact score durations, locate events in grouped bars, combine repeating parts, identify simultaneous attacks, and project the result into ticks and elapsed time. It can tell whether a coincidence was present in the score or introduced by rounding. The same client runs from an extracted crate, with the full example, checked documentation and no dependency on mt-rs.

Two retired operations motivate the project. Ozan Kaşıkçı introduced [duration conversion](https://github.com/music-comp/mt-rs/commit/bd5ef8cf8598e74e1b5e741346f363392ac78b1f) and [elapsed time](https://github.com/music-comp/mt-rs/commit/304679626d890ef5821f0efbe9fe07fc21e003b3). Duncan [removed the MIDI module](https://github.com/music-comp/mt-rs/commit/352a2b9e713e6454e993db40c29331a2cff93658). Preserve the [original dispositions](../project01-extract-general-maths/arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/artifacts/files.md#timing-disposition), attribution and applicable MIT notices. Reimplement the useful maths from its contract. Record the derivation in the shipped notice and test both agreement and deliberate corrections.

The provider owns quantities and transformations. A musical client owns note spelling, written rests and ties, accents, instrument assignment and the interpretation of a group as a beat. A file writer owns field limits, event ordering on the wire and encoding. The [current mt-rs example](https://github.com/music-comp/mt-rs/blob/0b50f66674f48339b1c13230216ac80bb2d8be00/crates/mt/examples/support/mod.rs#L249) validates an integer tempo payload. That is a distinct contract. This project supplies a possible adoption path, with no mt-rs changes or restoration of playback.

## Roadmap

| Arc | Capability delivered to a caller | Destination and prerequisites |
|---|---|---|
| 01 · Exact durations and ticks | Build a duration from fractions, dots and tuplets. Subdivide a span and render its boundaries on an explicit tick grid. **First usable increment.** | Public score and grid operations, worked subdivision example. Uses existing ratio arithmetic. Owns the duration half of DM-05. |
| 02 · Tempo and elapsed time | Give a tempo its beat unit, convert ticks or exact positions to elapsed time, and follow a change of tempo in either direction. | Public tempo and timeline operations, example with a sustained span across a change. Uses Arc01. Completes the elapsed-time half of DM-05. |
| 03 · Metre and rhythmic cycles | Construct grouped bars, locate an attack, measure gaps around a cycle and translate a pattern across a bar line. | Public metre and pulse-pattern operations, example comparing two groupings of six. Uses Arc01 and existing cyclic operations. Independent of Arc02. |
| 04 · Interlocking parts | Align cycles with different periods and phases, retain every contributing attack and distinguish exact from projected meetings. | Public alignment operations and the packaged *Where We Meet* example. Uses Arc03 for cycles, Arc01 for the grid and Arc02 for elapsed time. |

Each arc includes the public entry point, examples, documentation, failure cases, integration tests, package inspection and independent review of that increment. Plan its slices when the arc opens. Project acceptance repeats the combined exercise through the public API.

## Mathematical contract for review

### 01 · Score and grid

Use one quarter note as the score unit. Score positions start at zero and increase to the right. A sounding span and a subdivision count must be positive. Allow zero elapsed time and coincident event positions. Distinguish positions, spans, tick counts, ticks per quarter (PPQ) and physical time at the public boundary. Use reduced checked fractions. Reuse [PositiveRatio](https://github.com/music-comp/discrete-maths/blob/8aa82260acb8352100c041dd85f25df7531a9b37/src/ratio.rs) for positive factors without weakening its zero rejection. Specify representable bounds and error precedence before implementation. Cancel factors and widen before narrowing. Report invalid data, inexact conversion and range failure separately.

- One dot scales by 3/2. Two written dots give 7/4. Two successive 3/2 transformations give 9/4. Keep these operations distinguishable. A tuplet of n in the time of m scales each member by m/n, with both counts strictly positive. Compose factors before projecting. At PPQ 5, a quarter scaled by 2/3 and then 3/2 returns five ticks. The old inner division produced three and the outer division four.
- For positive PPQ p, import t nonnegative ticks as t/p quarters. Project q quarters to qp ticks. An exact export rejects a fractional tick. Offer explicit floor, ceiling and nearest with ties to even. Quantise the absolute boundaries once and difference adjacent results. Preserve equal boundaries and identify collapsed positive spans. Do not shift the next event to force a minimum length.
- Seven equal parts of one quarter at PPQ 480 have nearest boundaries `0 69 137 206 274 343 411 480`. At PPQ 3360 they are all exact. An independently rounded duration repeated seven times would give 483 ticks on the first grid.

### 02 · Elapsed time

For a positive rate b in beats per minute and a beat spanning u quarters, a span of q quarters takes **60q/(bu) seconds**. Integer and fractional rates use the same rule. A dotted quarter at 60 and a quarter at 90 give the same elapsed time. The beat unit is explicit even in compound metre. At 137 quarter notes per minute, 137 quarters take exactly 60 seconds. The legacy integer milliseconds per beat yield 59,869 ms.

Use exact nonnegative elapsed positions. Convert to integral clock units only on request with the same declared rounding choices. A stepwise tempo map starts at score zero with strictly increasing change positions. Each rate applies from its boundary up to the next, and the final rate continues. Integrate each segment and sum before rounding. Invert the exact continuous map, including the boundaries. Reject a missing origin, duplicate or unordered changes, zero rate, zero beat unit and out-of-domain queries. Inverting rounded values cannot promise the original position.

### 03 · Grouping and phase

Represent a bar by an ordered sequence of positive group sizes and an exact pulse unit. Equal bar lengths need not imply the same grouping. Six eighths grouped `3+3` and `2+2+2` differ at pulse two. Use zero-based half-open bars and retain the offset within the group. The endpoint belongs to the next bar. Grouping alone does not prescribe emphasis.

Separate a strictly ordered set of unique pulse locations from a stream of labelled attacks. Support silence explicitly. A singleton has a full-cycle gap. Reuse [cyclic distances, gaps and signed carry](https://github.com/music-comp/discrete-maths/blob/8aa82260acb8352100c041dd85f25df7531a9b37/src/cyclic.rs) where their preconditions apply. Preserve absolute phase as well as cyclic shape. Translating pulse zero by −1 in a six-pulse cycle gives pulse five and carry −1. The signed carry is observable even when an absolute score query before zero would be invalid.

### 04 · Alignment

For commensurate rational periods, derive an exact common pulse and a checked repeat span. Keep the declared cycle distinct from any shorter repeat in its contents. For integer periods a and b on a common grid, the pair repeats after lcm(a,b). Two single-attack phases can coincide exactly when their difference is divisible by gcd(a,b). Test periods four and six with offsets zero and one, then zero and two. The first pair never meets. The second meets at eight modulo twelve.

Query a bounded half-open window. Preserve source identity, multiplicity and stable input order on ties. Return exact times first. Group projected collisions separately. A silent voice contributes no attacks. Specify output limits and reject unrepresentable grids or oversized requests before unsafe allocation. A change of phase between bars is an explicit change to that part.

## Composition check

Use the two bars above in a fresh downstream program. Each attack lasts one sixteenth note. Use a separate sustained test span across the tempo change.

| Observation | Expected result |
|---|---|
| Exact onsets in eighths from the start | Left `0 2 4 6 8 10`, right `0 3 7 10`. Ten labelled attacks at eight distinct times. |
| Meetings | Quarter positions 0 and 5, ticks 0 and 2400 at PPQ 480, elapsed seconds 0 and 3. |
| Bar line and end | Quarter 3 at 2 seconds, quarter 6 at 7/2 seconds. No repeated attack at the exclusive end. |
| Sustained span | Quarter 5/2 through 7/2 lasts 7/12 second. |
| Change one fact | Remove the right-hand delay. The second meeting moves to quarter 3. Change only the tempo and exact meeting positions stay fixed. |
| Coarse clock | At PPQ 1, positions zero and 1/7 round to the same tick under nearest. They remain distinct in score time. |

The score table is a playable lesson and an independent expected result. A Rust example should print the parts and meetings. A future renderer may consume those values. Listening judgements are outside the numerical acceptance criteria.

## Delivery and authority

- Start from [0.2.0](https://github.com/music-comp/discrete-maths/tree/8aa82260acb8352100c041dd85f25df7531a9b37), Rust 2024 and MSRV 1.91.0. Keep the positive ratio, cyclic, graph and transport APIs compatible. No new dependency is assumed. Review any change to numeric bounds, dependency policy or public semantics with Duncan.
- Follow [AGENTS.md](../AGENTS.md). Use Rust for all custom tests, probes and helpers. Run the [native checks](https://github.com/music-comp/discrete-maths/blob/8aa82260acb8352100c041dd85f25df7531a9b37/.github/workflows/ci.yml) on stable and 1.91.0, including warnings-denied Clippy and rustdoc, release-mode timing tests, package listing and extraction. Keep *Four Returns* runnable. The manifest currently lists only its example directory. Include the new examples and extend CI’s explicit test list and branch triggers when the source branch is selected.
- Put a small entry in the README, the first exercise in the introductory guide and the combined study in the examples. Rustdoc owns units, limits and error semantics. Check the packaged examples and a separate consumer using the extracted crate. Keep hosted CI and publication distinct from local proof.
- Duncan owns scope and final acceptance. Sophie plans the project and opens each arc with Duncan. The default two-contributor workflow separates CDC planning and review from CC implementation. No implementation context has been assigned. This planning request starts no arc, Autonomous Mode run, source branch, version bump, push or release.
- Use the standard arc and slice records. Preserve issued prompts and corrections. Stop after five refinement passes for re-scoping. Independently reproduce each increment in `cdc-verification.md`, reconcile child findings in the owning `closing-report.md` and update the parent plan and ledger by dated amendment. Require independent project composition review and Duncan’s explicit decision. Record retrospectives according to the selected workflow.

Continuous tempo curves, expressive timing, inferred metres, notation parsing, MIDI files, device clocks and audio scheduling are outside this proposal. Revisit these when a caller supplies a concrete requirement. A later mt-rs adoption decision belongs to its own project.

## Version History

- **v1.0 · 29 December 2026.** Proposed the four-arc roadmap and project acceptance criteria from the paired timing deferral. Duncan confirmed the shorter planning directory name.
