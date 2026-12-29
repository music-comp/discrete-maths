# discrete-maths · Fixes backlog

[Project plan](project-plan.md) · [Ledger](ledger.md) · [Companion backlog](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md)

## 1. Full fixes pass across both libraries

**Local pass complete · 24 December 2026.** [Arc07](arc07-full-fixes-pass/closing-report.md) · [Detailed checks and fixes](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Independent review](arc07-full-fixes-pass/cdc-verification.md). The reviewed release commits are discrete-maths 2f32bf25ec4bca03190626ffd6351d9b56ad703f and mt-rs e0481968d9b093d381e169a0305c89e002a05259. The six extraction arcs remain intact.

[Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/51672662338) and [adopter CI](https://github.com/music-comp/mt-rs/actions/runs/51672666763) passed at 62ab685055a23771f5e443b04b2fdffa5b18e513 and 201904aa3839ca167e4ec9439985611cf7d9b29a before remediation. Neither planning branch has a push workflow. Post-fix hosted checks remain open under DM-06.

Both Rust versions passed all six configurations locally, including 1,114 all-feature workspace results each. Four cold and warm package runs passed. All 55 programs ran on each compiler. The comparison covered 162,663 observation rows, 104 CLI lines, 64 dyad lines, 7,018 graph CLI lines, 2,101,092 ordered paths, 10,668,000 ascending MIDI quartets, 49 Four Returns rows and byte-identical MIDI. See the detailed checks for per-test baselines and artifact digests.

- [x] Audit both complete libraries together, including inherited code, the CLI, examples, package contents, dependencies, documentation, workflows and test infrastructure. Review every arc and slice ledger, correction, verification, retrospective and closing report alongside open issues and new changes on main. Include findings outside the extraction itself.
- [x] Give each finding one owning repository, evidence, impact, reproduction, expected behaviour and a regression check. Link matching entries across repositories. Recheck earlier corrections against the final pair. Separate already fixed items, genuine defects, research hypotheses and release prerequisites.
- [x] Fix every confirmed defect. Record the repair commit and independent result beside each item. Explain any false positive or duplicate. Keep unresolved items visible until fixed or explicitly deferred by Duncan with a reason and a condition for reopening.
- [x] Verify the corrected GitHub workflows on the paired migration commits (DM-06 and MT-06).
- [x] Verify the ordinary maths dependency in a fresh client and mt-rs (DM-04). The mt-rs package release remains tracked in MT-03.

## Release checklist for discrete-maths 0.2.0

**Published 29 December 2026.** [Crates.io](https://crates.io/crates/music-comp-discrete-maths/0.2.0) · [GitHub release](https://github.com/music-comp/discrete-maths/releases/tag/0.2.0) · [Rust API](https://docs.rs/music-comp-discrete-maths/)

- [x] Reviewed the changes since 0.1.0. The Rust source additions leave existing definitions in place. Checked licences, attribution and the 54-file package. Switched both dependency examples to `music-comp-discrete-maths = "0.2"` and linked the version-free API page.
- [x] Verified [release CI](https://github.com/music-comp/discrete-maths/actions/runs/52595646606) and [main CI](https://github.com/music-comp/discrete-maths/actions/runs/52595890502) on stable and Rust 1.91. Both branches and the annotated tag `0.2.0` resolve to `8aa82260acb8352100c041dd85f25df7531a9b37`.
- [x] Ran clean locked packaging and publication dry run with Cargo 1.95.0. Published the crate and compared the public download byte for byte with the verified archive. Its VCS revision matches the tag. The registry and archive SHA-256 agree at `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`.
- [x] Verified the rendered README, docs.rs and all 14 Rust programs from the README and guides on Rust 1.91 and stable against both the candidate archive and the registry.
- [x] Verified [mt-rs](https://github.com/music-comp/mt-rs/tree/release/0.9.x) with a fresh registry lock, one copy of the release, all-feature tests and a local CLI install. Project04 remains open.

## Current entries

Add findings here as they arise. Keep the full pass first and preserve closed entries with their evidence.

### DM-11 README and introductory how-to

**Public documentation verified at `968015a`.** [Explore review](arc08-release-documentation/closing-report.md#explore-navigation--29-december-2026) · [Results](arc08-release-documentation/closing-report.md) · [Lesson decisions](arc08-release-documentation/slice01-reader-path/artifacts/example-decisions.md) · [Independent verification](arc08-release-documentation/slice01-reader-path/cdc-verification.md). [Delivery evidence](arc08-release-documentation/closing-report.md#public-delivery--29-december-2026).

- [x] **Check the claims.** Read the code, comments, rustdoc, examples and prose together. Reproduce the behaviours described and check versions, defaults, prerequisites and limitations. Replace inflated or unsupported claims with precise statements. Fix errors where they originate. For an implementation defect, add a Rust regression test and rerun affected checks. Check mathematical assumptions, domains, units, rounding, ties and the limits of any generalisation. Distinguish exact ratios from floating-point approximations. Preserve attribution.
- [x] **Remove duplicate lessons.** Match each README example by learning goal against `examples/`, including the multi-file `four_returns` program. Note the destination for each snippet. Where a runnable example already teaches the lesson, remove the inline copy and link to the program with its run command. Do not copy it again into the guide.
- [x] **Assess what remains.** For each example, name what a newcomer can now do and what the result teaches. Cut repetitions, unexplained output and examples that add no understanding. Simplify setups that hide the point. Save useful, distinct lessons for the guide.
- [x] **Trim the README.** State who the library helps. Show the dependency and smallest working Rust integration, one or two everyday capabilities and one or two distinctive ones. A single example can cover several goals. Link directly to runnable examples and the introductory how-to. Move extended explanations to the guide and API inventories to rustdoc. Retain essential compatibility, licence and credit information.
- [x] **Write the introductory how-to.** Start with a concrete question in a fresh Cargo project. Give prerequisites, complete runnable steps, expected results and plain-language interpretations. Introduce one idea at a time, then offer a variation, a likely pitfall and links for deeper exploration. A reader might start by rotating through a small collection, then ask how the index can return to its starting point while the sounding note rises an octave. Let them predict a downward crossing before running it.
- [x] **Local replay.** Both compilers passed the [package and reader checks](arc08-release-documentation/artifacts/package-review.md).
- [x] **Verify the reader’s path after delivery.** Follow the README and guide from scratch as an external user. Run every retained snippet, command and linked example with the stated features on minimum and stable Rust. Check output, links and anchors on GitHub and in the package preview. Verify the `music-comp-discrete-maths` package preview and its explicit Cargo `include` list. Ensure readers can reach the guide and example assets from the packaged README. Keep the walkthrough usable without `mt-rs`.

- [x] **Registry follow-up.** Verified the rendered README and fresh applications against crates.io. See the [release checklist](#release-checklist-for-discrete-maths-020).

### DM-01 · Reconcile every mathematical operation

**Reconciled locally. The operation register joins all six families to their owners. The remaining CLI conversion now delegates to Pitch. No additional provider Rust repair was required.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

[Arc06 evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md#ownership-and-historical-coverage) covers 65 historical and 161 current Rust paths plus the assignment and optimisation callers. Reconcile the current and inherited operation inventories under [P07–P16](ledger.md). Revisit retained arithmetic and check for duplicate or stranded algorithms, incorrect boundary handling, missing provenance and gaps in published documentation. Confirm each graph operation uses petgraph wherever it can, including compositions. Check [the graph inventory](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#ownership-and-historical-coverage) against the final pair.

### DM-02 · Make the paired package checks reproducible

**Repaired and retested. Each stage owns its cache. No recurrence of the shared unpack failure. The separate source override collision has a locked release-client regression.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

Arc06 passed with offline staging on both compilers. This does not explain the earlier concurrent unpack failure. Concurrent clients saw an existing .cargo-ok file while unpacking thiserror 2.0.24. [A fresh offline run passed](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks). Check separate caches or serial preparation and run both compilers from cold and warm caches. Confirm the selected 1.91.0 toolchain includes the required components. Record whether the race can be reproduced and how the chosen setup prevents it.

### DM-03 · Verify coverage accounting

**Explained. The linked incremental test loses an unexecuted filter region. The provider archive retains it. Both settings covered 8,587 lines.** [Evidence](arc07-full-fixes-pass/slice01-audit-and-repair/closing-report.md) · [Review](arc07-full-fixes-pass/slice01-audit-and-repair/cdc-verification.md).

Original observation and assignment

Both Arc05 profiles covered 8,458 lines. Both Arc06 profiles covered 8,569 lines, out of 8,911 and 8,912 respectively. I re-exported all four original profiles. In each pair only one includes the unexecuted Graph::edges predicate on graph.rs line 147. That accounts for the 243 versus 244 graph lines. [Arc05 evidence](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md#delivery-checks) · [Arc06 evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md#coverage-accounting).

Repeat with matching compiler, target, feature set, test binaries and coverage tools. Compare the JSON segments at columns 37, 38, 41 and 42. Record why the closure appears in only one report and check the separate dependency warnings using llvm-cov export --dump. Preserve both original results.

### DM-04 · Provider release dependency

**Complete.** The [release checklist](#release-checklist-for-discrete-maths-020) records the public download, checksum and unpatched downstream verification. [MT-03](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md) covers the separate mt-rs release.

### DM-05 · Historical rhythm calculations

**Deferred by Duncan on 29 December 2026 to discrete-maths Project06 · Rhythm and Musical Time.** [Timing evidence](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/artifacts/files.md#timing-disposition) · [MT-05](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/backlog.md#mt-05--historical-timing-scope). The retired Duration::to_ticks and duration_to_ms have no active callers. The [Project06 roadmap](../project06-rhythm/project-plan.md#roadmap) now assigns these requirements to Arcs 01 and 02. [RT02–06, RT11 and RT13](../project06-rhythm/ledger.md) track exact durations, tick grids, tempo, rounding, overflow and credit. Implementation remains pending. The paired migration stays closed.

### DM-06 · Verify the corrected workflow on GitHub

**Verified.** [The provider run](https://github.com/music-comp/discrete-maths/actions/runs/51811031814) passed both jobs at `2f32bf2`. [The mt-rs run](https://github.com/music-comp/mt-rs/actions/runs/51811038408) passed all six jobs at `e0481968`. That commit contains the workflow from `98aeec4` unchanged and its checkout action selects exactly `2f32bf2`. These historical results cover the migration workflows. The main-only Codecov upload and the next release candidates require separate checks.

## Next project · Musical transport

**Intake for discrete-maths 0.2.0 · 28 December 2026** · [mt-rs Project11](https://github.com/music-comp/mt-rs/blob/planning/project11-musical-transport/project-plan.md) · [Consumer ledger](https://github.com/music-comp/mt-rs/blob/planning/project11-musical-transport/ledger.md) · [Accepted Project03](../project03-groups-fibres/closing-report.md)

**Assigned 28 December 2026** · [Project05 · Transporters and integer lifts](../project05-transporters-and-lifts/project-plan.md) · [Acceptance ledger](../project05-transporters-and-lifts/ledger.md)

Project05 Arc01 and Arc03 own DM-08. Arc02 owns DM-07. TL14 tracks the conditional DM-09 decision with Project04 D3. [Project05 technical review](../project05-transporters-and-lifts/closing-report.md) verified DM-07 and DM-08 at `5b3152b` and confirmed a justified no-op for DM-09. Duncan [formally accepted Project05](../project05-transporters-and-lifts/closing-report.md#formal-acceptance) on 28 December 2026. The accepted Project03 decision remains intact. The baseline is `9c5ac78`. Before the 0.2.0 API is frozen, give each proposed addition a disposition with a provider owner, the consumer rows, independent checks and a source or package pin. Record new findings here under the next unused DM identifier. Update the consumer plan if an adopted contract changes.

### DM-07 · Enumerate all witnesses of a finite action

**Implemented and independently verified locally · 28 December 2026 · MT11-01–03.** [Arc02 handoff](../project05-transporters-and-lifts/arc02-transporters/closing-report.md#provider-handoff) at `a17134e` supplies `FiniteAction::transporters`. Preserve each acting element and its order. TL05–07 passed on `5b3152b`. Consumer adoption remains with Project11.

**Original request at `9c5ac78`.** [FiniteAction](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/src/group.rs) exposed one witness, a stabiliser and induced maps. A caller can scan `group().elements()` with `induced` and `apply`. The requested generalisation is a checked, complete transporter query `{g ∈ G : g·x = y}`, retaining acting elements even when their induced maps agree.

- Prefer a stable iterator in existing group order. Invalid points are errors. Valid unreachable pairs give an empty result. The first result agrees with `witness` and the diagonal agrees with `stabilizer`. A witness w gives the same set as w Stab(x) and Stab(y) w. Verify the product order on a noncommuting example.
- Distinguish the 24 slot permutations from the six induced pairing maps. There are eight witnesses between each ordered pair of pairings. In the 228-point action, direct enumeration gives 3,456 ordered pairs with one witness, 864 with two, 72 with four and 47,592 with none. The opening set is fixed by T₀ and I₉.
- **Decision test.** Full results are required by the musical API. If the existing composition is the preferred interface, provide its checked example and document order, error and multiplicity behaviour. This is an API refinement with a working fallback.

### DM-08 · Carry an integer displacement along a finite connection

**Implemented and independently verified locally · 28 December 2026 · MT11-07–12.** [Arc01](../project05-transporters-and-lifts/arc01-integer-lifts/closing-report.md) supplied checked integer edges and walks. [Arc03](../project05-transporters-and-lifts/arc03-registered-returns/closing-report.md#provider-handoff) adds destination comparison, coordinate changes and bounded search at `5b3152b`. TL01–04 and TL08–13 passed together at that pin. Consumer adoption is separate.

**Original request at `9c5ac78`.** [Connection](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/src/transport.rs) carries finite ranks. [Bounded search](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/src/transport/search.rs) can carry a payload through a caller’s step function. A prescribed route also needs checked composition and inversion of the displacement for each starting rank. An existing finite lift plus a caller-side fold can express it. Put that reusable law in the provider so playback, comparison and search agree.

For an edge e from x to y with permutation pₑ and one signed integer cₑ(i) per source rank, carry `(i,k) ↦ (pₑ(i), k+cₑ(i))`. This is a lift by integer translations. The caller chooses the unit and representatives. mt-rs supplies the semitone rule and calculates the octave offset by matching a carried tuple to its chosen target representative. No chord types or MIDI limits enter the abstract operation.

- For consecutive edges e then f the offset is `cₑ(i)+c_f(pₑ(i))`. The reverse offset at pₑ(i) is `−cₑ(i)`. A change of representative at x by bₓ(i) periods gives `c′ₑ(i)=cₑ(i)+bₓ(i)−bᵧ(pₑ(i))`. Reconstruct the same physical result in both descriptions. Treat rank permutations separately from shifts of representatives.
- **Minimal witness.** On a two-state fibre let a loop exchange ranks with offsets [0,1]. Its square fixes both ranks and increments k by one. Replacing both offsets by a single integer would give an even displacement. Exercise this on a triangle with identity tree edges and the exchange on the closing edge. Reversing the loop removes the displacement. Use the same logic for a four-cycle with offsets [0,0,0,1].
- **Catalogue witness.** On {0,1,4,7} → {0,1,4,8}, the four quintal successor ranks go to [1,2,3,0] with offsets [0,0,0,1]. Taking the supplied seeds and their next three rising representatives, 290 of 1,200 directed edges have nonconstant offsets over the eight states. This count depends on the representatives. The full four-lap return of +1 common octave is independent of that choice.
- **Acceptance.** Reuse checked edge maps and graph traversal. Check arity, missing or inconsistent reverse data, empty and repeated walks, concatenation, endpoint comparison, inverse at the permuted rank, representative shifts and overflow including negation. Test every source state against independent registered playback. Dropping k must recover the original finite lift. Keep infinite translation behaviour out of finite subgroup enumeration. Preserve the distinction between an abstract inverse and an out-of-range musical move.
- **Decision test.** Prefer the smallest checked extension that supplies both step and path behaviour. If an existing provider composition suffices, demonstrate the laws above on the packaged candidate and name its owner. Reassess before Arc04 if neither route is available.

### DM-09 · Check for repeated periodic index arithmetic

**No shared primitive needed · 28 December 2026.** [TL14 evidence and re-entry](../project05-transporters-and-lifts/closing-report.md#periodic-arithmetic) compares `5b3152b` with D3 `7b48ba9`. The common operation is standard Euclidean division. Exact movement has relative carry while the frequency grid has an absolute period. Reopen if two callers duplicate the same checked law and failure semantics. Repeat both sets of checks on the combined release.

**Original watch · traversal and acoustics · MT11-04–05, MT11-14.** [PeriodicScale](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/src/traversal/transposition.rs) moves an exact member of an integer collection. [Acoustics D3](../project04-acoustics/project-plan.md#d3--arbitrarily-spaced-periodic-collections) will choose a nearest member in logarithmic distance. Retain those separate contracts.

D2 at `a9aa431` exposes equal-division values and nearest indices. At D3 review, check whether both need checked signed division into a period and a local degree and reconstruction by `j = kn+i` with `0 ≤ i < n`. For n=4, −1 decomposes as (−1,3). Compare −4, 0, 3, 4 and representational limits. Keep the origin and the meaning of carry explicit. Prefer Euclidean division and existing operations if adequate. Open implementation work only if two real callers duplicate the same checked law. This item does not block Project11 or 0.2.0.

### DM-10 · Simplify two README examples

**Done locally · 28 December 2026.** [Candidate `7d25076`](../project04-acoustics/artifacts/uat-0.2.0/README.md) removes the two wrappers. All 33 combined README examples and the external Clippy check passed on both compilers.

**Original finding.** In the [Project05 external client](../project05-transporters-and-lifts/artifacts/acceptance/README.md#distribution), try `cargo clippy --locked --offline --lib -- -D warnings` on Rust 1.91.0. Including the README as crate documentation flags `clippy::needless_doctest_main` in “Finite frames and cyclic positions” and “Signed distances and finite actions” (lines 302 and 321 at `5b3152b`). Both wrappers were present at `9c5ac78`. The library’s own CI and all 30 README tests pass. In a disposable copy, removing only these two wrappers and unindenting the bodies passed Clippy and all 30 examples on both 1.91.0 and 1.101.0.

### Reproduce the planning examples

The [standalone Rust calculation](../artifacts/check-musical-transport.rs) takes inputs from [the accepted example](https://github.com/music-comp/discrete-maths/tree/9c5ac78a19640b1cc5a3d558245a2349b178c81c/examples/four_returns). Run the following from an exact checkout of `9c5ac78`, with the existing planning worktree at the path shown. The calculation uses direct modular arithmetic, sorted sets and single-slot moves. Its observations support the proposals. Delivery requires independent tests against the future public API.

```text
rustc --edition 2024 -D warnings ~/lab/music-comp/discrete-maths/.worktrees/planning/artifacts/check-musical-transport.rs -o /tmp/check-musical-transport
cd examples/four_returns
/tmp/check-musical-transport
```

The same run checks the three phrases in [The Borrowed Step](https://github.com/music-comp/mt-rs/blob/planning/project11-musical-transport/project-plan.md#the-borrowed-step) and all 49 original tuples. The numerical references concern the selected catalogue and score. They make no claim about which arrival a listener prefers.
