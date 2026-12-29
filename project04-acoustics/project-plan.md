---
project: project04-acoustics
version: '1.10'
status: open
depends-on: ["music-comp-discrete-maths 0.1.0 public baseline"]
blocks: ["music-comp/mt-rs project10-harmonics, by paired increment"]
related: ["project03-groups-fibres", "project02-remaining-maths"]
---

# Project04 · The mathematics of acoustics

[Acceptance ledger](ledger.md) · Paired with `~/lab/music-comp/mt-rs/.worktrees/planning/project10-harmonics/project-plan.md` · [Coordination note for Project03](#coordination-and-release-boundaries)

Start at 110 Hz. The third harmonic is 330 Hz. The seventh is 770 Hz. Bring the seventh down two octaves by dividing by four to obtain 192.5 Hz. Its exact position relative to the fundamental is 7/4. The comparison with a tuning is a separate question.

## Standing charter

Project04 is the continuing home of reusable acoustics mathematics. The first commission is the mathematics required by Project10. Future work enters through a new dated scope decision, the next unused arc number and new ledger rows. Reuse or extend existing operations after checking their consumers. Preserve every completed checkpoint and record fresh regression evidence when a later change touches it. A new acoustics capability can serve another consumer independently of mt-rs.

**After D3, close the arc and leave this project open.** Do not produce a Project04 closing report, mark the project closed or invent a placeholder Arc04. Only a separate decision by Duncan can retire the standing project. No ongoing implementation or monitoring is implied.

## Outcome and scope

A Rust caller can enumerate positive integer multiples, reduce ratios exactly, locate the nearest member of a repeating frequency collection and recover the signed distance from it. Supply these operations in `music-comp-discrete-maths`. The first usable increment is a public, checked iterator plus exact normalisation. Each increment includes tests, examples in rustdoc and the source README, and a working client of the package.

This project owns ratios, index arithmetic, logarithmic coordinates, nearest-point decisions, boundary behaviour and numerical errors. Project10 owns Hz as a musical input, the 1,200-cent convention, note names, reference pitches, temperament policy, MIDI, serialization and presentation. No pitch-name tables, MIDI bounds, CLI or dependency on the consumer enter the provider. No change to the interpretation of Project03’s integer `PeriodicScale`.

## Paired delivery order

| Pair | discrete-maths supplies | mt-rs adopts | Prerequisites and handoff |
|---|---|---|---|
| 01 · The sounding series | **D1** · Checked integer multiples and exact ratios reduced into one period. | **M1** · A library user can request the ordered series from a frequency, with partial numbers and exact octave-reduced ratios. | D1 has no transport dependency. M1 takes the reviewed D1 crate and tests 110 Hz through partial 16. |
| 02 · Find the nearest note | **D2** · Signed logarithmic intervals, equal divisions and nearest registered degree. | **M2** · Named or Hz input, reference pitch, 12-EDO comparison and conditional MIDI through the library and `mt harmonics`. Table, Markdown and JSON v1. | D2 uses the validated quantities of D1. M2 needs M1 and the D2 package. This is the first complete CLI. |
| 03 · Check the temperament boundary | **D3** · Nearest member of an explicitly spaced repeating collection, with period carry. | **M3** · Use the comparison interface for a caller-supplied periodic table in a Rust example and test fixture. Verify the 12-EDO CLI and a pure fifth stack through the same pipeline. | D3 uses D2. M3 needs M2 and D3. Only 12-EDO ships as a named temperament here. |

D and M identify the provider and consumer in these two plans. Work in pairs. After reviewing Dn, hand its **unpacked crate** to Mn immediately. Close the pair on one tested combination before advancing to the next. A provider change that affects an adopted result reopens its consumers for replay. No dependency from the maths crate back to mt-rs.

**Acceptance boundary.** Project04 is a standing acoustics project. D1–D3 describe the initial harmonic-series work. After independent D3 package review, M3 can adopt that pin and finish musical testing. Close M3 on the paired evidence. Record an independently verified **harmonics checkpoint** at D3 close in its report, the Project04 ledger and version history. Only the Project10 project gate waits for this checkpoint. Include the exact provider revision and the range of evidence covered. Project10 can then seek its own acceptance. Keep Project04 open for later capabilities. There is no dependency on a future Project04 close.

## Mathematical design

Target a focused public API under `src/`, with a proposed `ratio` module for D1 and `logarithmic` module for D2–D3. Check the integration base for existing operations and name clashes first. Keep the dependency direction one way. The first public examples should stand on their own in rustdoc. The [Project03 roadmap](../project03-groups-fibres/project-plan.md) supplies the integration context.

### D1 · Multiples and exact reduction

For finite `x > 0` and a positive inclusive maximum N, enumerate `(n, nx)` in increasing index order from 1 through N. Keep n integral. Calculate each term directly so rounding cannot accumulate from the previous term. Reject invalid bounds and non-finite or unrepresentable results explicitly. Check requested work before allocating and expose a lazy route for callers. Document representable index and product limits. The musical CLI may impose a smaller resource limit.

For a positive rational q and rational period P > 1, return a coprime fraction r and signed exponent k with `q = r P^k` and `1 ≤ r < P`. Demand integer witnesses for the inequalities. Cancel before checked products, report overflow and avoid floating logarithms at exact boundaries. For P = 2 and integral n the denominator before cancellation is `2^floor(log₂ n)`, obtainable from the leading bit. Thus 6 gives 3/2 with k = 2, 7 gives 7/4 with k = 2, and 8 gives 1/1 with k = 3. A reduced ratio alone discards register. Retain k for reconstruction. Test a fraction below unity and a non-octave period. Review existing integer utilities and established Rust rational types before introducing a new dependency. A general arithmetic library is beyond this project.

### D2 · Logarithmic distance and equal divisions

Given a positive anchor a, period P > 1, divisions m > 0 and signed index j, the lattice is `a P^(j/m)`. Locate a positive target x in this **unbounded registered** sequence. Return the chosen index, its value y and signed base-two error `log₂(x/y)`. Reject non-finite inputs, unsupported indices and unrepresentable outputs. Avoid forming extreme intermediate ratios that overflow or underflow when the logarithmic answer exists. Preserve precision near equality. Logarithmic distance corresponds to comparing pitch intervals. [Tuning and cents](https://theory.stanford.edu/~blynn/sound/tuning.html)

Choose the minimum absolute log distance. At an exact tie prefer the lower frequency. Specify deterministic treatment of representable boundary values before coding. Test exact midpoints such as 2 between 1 and 4 and the representable values immediately to either side. At 145 between 100 and 200 the upper point wins. Nearest by linear distance would choose 100. Scaling both target and anchor equally preserves the index and residual. The additive coordinate is `log_P(x/a)`. Integer translation in this coordinate corresponds to multiplying the frequency by P.

### D3 · Arbitrarily spaced periodic collections

A validated increasing collection `1 = r₀ < … < rₘ₋₁ < P` generates `a rᵢ P^k`. Return the degree, signed period, realised value and signed error. Compare neighbours across the period boundary, including below the anchor. Reconstruct index `km + i` using checked signed arithmetic. Reject duplicate, unordered, empty and out-of-period input. Reuse D2’s distance and tie policy. An explicit equal-division table must agree with the equal-division implementation away from representation-sensitive ties. Test those ties separately with exact witnesses.

The first irregular example uses period 2 and ratios [1, 3/2]. With anchor 100, 180 maps to 200 in the next period and 76 maps to 75 in the preceding one. These are examples of the general operation, with no named tuning system in the maths crate.

## Evidence for the harmonics checkpoint

Use Rust 2024, the declared Rust 1.91.0 floor and current stable unless the agreed integration base changes these. Run locked formatting checks, Clippy with warnings denied, debug and release tests, rustdoc with warnings denied, packaging and an external client against the unpacked result. Test every prior API on the selected base. Include independent integer reconstruction and a bounded brute-force search as oracles. Do not derive test expectations with the function under test. Verify exact discrete outputs. For ordinary cross-project examples require agreement within `1e-12` relative on frequency and `1e-8` cents absolute on residuals, with separate tests for numerical limits. Record uncovered limits explicitly. Reproduce the combined capabilities and all three consumer adoptions on the checkpoint pair. Record the result as evidence for Project10. Project04 remains open even when all current rows pass.

## Local integration for 0.2.0

The [combined candidate and UAT receipt](artifacts/uat-0.2.0/README.md) records the first local integration after Projects03, 05 and mt-rs 10 closed. The harmonics checkpoint is complete. Project04 remains open for future acoustics. The original branch isolation agreement below governed development. Duncan subsequently authorised local integration and consumer staging. Publication waits for mt-rs adoption and UAT.

## Coordination and release boundaries

**For the Project03 coordinator.** Acoustics needs no edits to groups, traversal, fibres, graphs or transport. Project03 keeps `release/0.2.x` and its scheduled work. At planning snapshot `d875995`, Arc05 on integral cycles and holonomy has opened after Arc04 at `9bcd2ff`. The published provider baseline is `1f81cad` (0.1.0), used by mt-rs `99dfc2d` (0.8.0). The active branch still declares 0.1.0 too. A version string alone cannot identify a candidate.

- Recheck the two live roadmaps, worktrees, source tips and declared versions at kickoff. Agree dedicated source worktrees and integration bases with Duncan and the Project03 coordinator before implementation. Prefer an isolated acoustics branch from an agreed stable base while Project03 is active. Leave existing release lines untouched. No new version or release line has been assigned.
- Coordinate edits to `src/lib.rs`, README, manifests, lockfiles, CI and planning indexes. Compare against the latest accepted Project03 baseline before combining. Run both sets of regressions on the combined revision. Escalate a shared API, dependency floor, release-order or branch collision before integrating. Neither project can silently adopt the other's unreviewed tip.
- Record the provider commit, tree, crate version and archive digest, consumer commit and tree, toolchains, dependency resolution and results together in the owning arc records. Reference that same pair in the sibling close. Send failures back to the owner with the smallest reproducible Rust case. Record changes to this agreement in **both** project histories.
- Build the packaged provider in isolation. In a disposable consumer copy use a version-compatible Cargo override to that unpacked archive, regenerating only the disposable lockfile as required. Check `cargo metadata --locked --format-version 1` and `cargo tree --locked -i music-comp-discrete-maths` for the actual path and a single provider. Fail a rehearsal that silently selects the published crate. Use no personal Cargo overrides or local paths in shipped manifests.
- Local acceptance can use that verified pair. Keep an unreleased consumer off shared release branches until its dependency can resolve in clean CI or an explicit candidate CI arrangement is agreed. If releasing, publish and verify the maths crate first. Resolve its registry version and checksum without overrides, rerun the consumer checks, then release the library before the CLI. Verify clean registry installs separately. Local results do not establish hosted CI or publication.

## Arc04 · Exact interval arithmetic

On 29 December 2026 Duncan commissioned [Arc04](arc04-exact-interval-arithmetic/arc-plan.md) following [Two routes to E](artifacts/harmonics-review/README.md). Support exact checked products and directed quotients in discrete-maths and use them in the mt-rs release examples. DA11–13 extend the standing ledger. Project10 and Project11 remain closed. This commission ends at local Arc04 acceptance.

## Authority and evidence

[Arc04](arc04-exact-interval-arithmetic/closing-report.md) closed locally after the initial harmonics checkpoint. The exact interval pair passed at discrete-maths `39fe0a5` and mt-rs `ebcfa3d`. Project04 remains open. Use the [new package record](arc04-exact-interval-arithmetic/artifacts/replay.md) for this pair. The earlier UAT archive lacks the checked interval methods.

Use the confirmed `planning` branch at `.worktrees/planning/project04-acoustics/`, sibling ledgers, dated histories and the owning slice’s `artifacts/`. Open detailed plans and prompts when their arc starts. Require `closing-report.md` and attributed `cdc-verification.md` with independent reproduction. At arc and project close, use a fresh reviewer or Duncan for composition and reconcile every finding. Include `cdc-retrospective.md` at each scale if Autonomous Mode is selected. Bring material contract changes back to Duncan. Keep all custom tests, generators and verification tools in Rust.

## Version History

- **1.0 · 27 December 2026** — Plan the acoustics provider and its three handoffs to Project10. Duncan selected `project04-acoustics` as a standing project. Planning baseline `d875995`. Project03 retains its current scope.
- **1.1 · 27 December 2026** — Open Arc01 in the paired local run. Preserve the Project03 branch and use an isolated Cargo override for unpublished package checks.
- **1.2 · 27 December 2026** — Confirm feature/acoustics from 0.1.0 and feature/harmonics from 0.8.0. Keep Project03 isolated.
- **1.3 · 27 December 2026** — Close the first pair locally at `a5914c3`. Carry this evidence into the eventual harmonics checkpoint.

- **1.4 · 28 December 2026** — Open the paired Arc02s after the hosted Arc01 checks. D2 owns the grid, the consumer owns musical policy.
- **1.5 · 28 December 2026** — Close Arc02 at `a9aa431` after independent paired verification. Carry its evidence forward to the harmonics checkpoint.
- **1.6 · 28 December 2026** — Open the paired Arc03s with the approved hosted Mac capacity exception. Close the consumer arc before recording the independently reproduced D3 harmonics checkpoint.
- **1.7 · 28 December 2026** — Close Arc03 on D3 `7b48ba9` and M3 `6f99e5e`. The initial harmonics checkpoint is recorded. Project04 remains open.
- **1.8 · 28 December 2026** — Combine the accepted D3 work with Project05 on local release/0.2.x. Recheck both sets of operations and stage one package for mt-rs without changing the accepted checkpoint.
- **1.9 · 29 December 2026** — Open the commissioned fourth arc, including the mt-rs 0.9.x adopter, with separate acceptance from D1–D3.
- **1.10 · 29 December 2026** — Close Arc04 after the paired consumer, package and independent composition checks. DA11–13 passed. Keep the historical UAT receipt, the original D1–D3 evidence and the standing project.
