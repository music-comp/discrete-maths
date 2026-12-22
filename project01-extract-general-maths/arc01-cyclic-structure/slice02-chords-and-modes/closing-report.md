# CC proposed close · Project 01 / Arc 01 / Slice 02

**Proposed-done pending CDC independent acceptance.** Initial assignment `arc01-cyclic-structure/slice02-chords-and-modes/cc-prompt.md` at planning 7c32931daf198113e9329425c5b1196e1d27a78f; refinement 01 `cc-prompt-iteration01.md` at planning 545ec5f657ffffee2f11c73862ef6498710b773b. CC /root/cc, selected GPT-6 Luna High. One refinement pass, documentation only.

## Identities and scope

Provider /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x, release/0.1.x, accepted cf645966426b5dd5fd81d038263c5b50729db2e5, read-only. Adopter /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/discrete-maths-arc01, project01/discrete-maths-arc01, base f56c915b2afe715f7f21c0fb4fca24e4669d2d60, final dbd48798122e05040bf69a40ab383f2eb416f09f. Initial implementation 717b519ec91432aca4aa2d040aec01cc50d76f0d, doc-only follow-ups 21b2225b5250debf839f0d293792feabf0bd38d4 and dbd4879. Implementation and lock identical across follow-ups. Clean final status. Protected main 40a54cb62ec55cbb40b934b61bc6ea4488fc3a64 retained pre-existing dyad changes. No planning or provider writes.

Exact diff has Cargo.lock, crates/mt/Cargo.toml, crates/mt/src/chord/mod.rs, crates/mt/src/quintal/{types,fiber,modes}.rs, crates/mt/tests/chord/test_identify.rs, crates/mt/tests/quintal/{test_fiber,test_modes}.rs, docs/discrete-maths-development.md. No other files. `git diff --check BASE HEAD` exit 0. Lock adds one local provider and one dependency edge in mt; no removals or other changes. The manifest retains version 0.1.0 only.

## Intake and readback

Read full issued prompt, slice plan and ledger, arc plan, project authority/design/coverage/adoption/completion and project ledger evidence, Slice 01 CDC acceptance, CLAUDE.md, workspace and mt manifests, library skill entry, collaboration and Rust entries and applicable project-management and Rust guides. Read named field-manual sections on ordered recognition, OTH rotation, CLI specimens and native/package checks. Read pinned Chord::from_string, Pitch::as_u8, PcChord construction/accessors/Serde, ChordScale construction/Serde, mode functions and OthMode construction/Serde/rotation, imports and module exports, existing tests, Makefile and complete CI matrix. Read full accepted provider cyclic API and implementation and historical chord witness 49–63. Recorded both source worktree lists, heads and statuses. Full scoped history and blame queries in provenance.log; use-sites.log records production callers and origin authors. Initial worktrees clean; protected main had the unrelated changes listed above. Conditional inputs coherent.

Pitch::as_u8 returns 0..11. Equal ordered endpoints yield a full period, so C C produces UnknownIntervalPattern([12]). The parser preserves order, validates all tokens and cardinality first, and has no closing edge. Only PcChord canonicalises, after range checking and before duplicate rejection. Its private representation and validating Serde ensure four strictly increasing residues below 12, so the checked provider call and byte narrowing cannot fail. ChordScale and OthMode continue to validate wire shape and recompute derived fields. The explicit temporary patch resolves the exact accepted provider, and the development lock is unsuitable as a registry release lock. Refinement 01 confines CARGO_HOME to a subshell so nested Cargo inherits the patch without leaking it into the parent shell.

## Operation and provenance reconciliation

Two unique mathematical operations extracted/delegated at three original production sites. The parser and musical policy remain local. No unresolved operation within this slice.

| Key | Current/historical witness and authors | Law, disposition, destination and use sites | Proof and residual |
|---|---|---|---|
| CY-GAP | mt-rs H 20c9f2ad846eb3126106c44b4f8b80bb6873fed3 src/chord/chord.rs Chord::from_string, formula 4eb377a529dcefdf7382c2c2480a9fc8fcb87b51 Reece McMillin, fbabefaab6edc8b428d5e74f8dbb5d7e4edc4245 Ozan Kaşıkçı; M f56c915b2afe715f7f21c0fb4fca24e4669d2d60 crates/mt/src/chord/mod.rs Duncan McGreggor, move cc84e276eb36f18762acf8f76483a12920c76f2d | Positive distance on 12 residues, equality 12. Adapted to provider cyclic::forward_gap; Chord::from_string calls for each adjacent ordered pair. | Literal major/wrap/equality/order/error tests. Parsing, first error, root and pattern vocabulary retained as musical policy. |
| CY-STEPS | mt-rs M crates/mt/src/quintal/fiber.rs ChordScale::new, historical origin f7237914f73f6376fa095714977088868d3e1d84 Duncan McGreggor, current validation 87f3d086df0ca023aa904a87db2cde8c0ff364da; modes.rs pc_chord_step_sequence 7b1e8ca20969bad68b004a436a7568d07b845579 Duncan | Four sorted distinct residues, adjacent differences plus closure. Adapted to provider cyclic::cyclic_gaps through private PcChord::cyclic_steps. ChordScale::new and pc_chord_step_sequence delegate. ChordScale::new also serves deserialization and chord_scale; pc_chord_step_sequence serves orbit_step_sequence, mode construction, mode collections, verification and collision checks. | 495 independent walks per path, 11,880 constructor permutations, literal Q777/Q686 and nonzero wrap, wire tests and CLI. Rotation, orbit selection and physical voicing remain local musical contracts. |

Both source operations were reimplemented through the accepted provider; original formulas removed from all three production sites. Tests retain independent arithmetic oracles. The provider contains the original MIT notice and its own licence, as checked in Slice 01. Current slice adds no copied source or notice changes. `provenance.log` includes full bounded log --follow, -S, blame -C -C and origin queries. `use-sites.log` and `removal-scan.log` capture production references and absence of old formulas at the migrated sites.

## Verification

Selected stable rustc 1.95.0 (59807616e), Cargo 1.95.0, exact MSRV rustc 1.91.0 (f8297e351), Cargo 1.91.0, cargo-llvm-cov 0.6.21. Local macOS aarch64 only. CI workflow inspected, including stable Ubuntu/macOS Intel/Windows and MSRV Ubuntu, no remote dispatch.

Original full matrix on 21b2225: `cargo test --workspace --all-features --locked` and `cargo test -p music-comp-mt --no-default-features --locked` with each of no feature, midi, serde, midi,serde; all five passed on stable and +1.91.0 with RUSTFLAGS=-D warnings. Independent target roots for stable/MSRV. Final commit differs only in documentation. Exact commands and full output in *.command, *.log, gate-results.txt.

Initial wrapper-only `make lint` and `make coverage-check` exited 2 because nested Cargo missed the CLI patch, reporting no matching provider. `make docs` passed. Retried with isolated CARGO_HOME/config.toml and cache symlinks, both native lint and coverage passed. Coverage 7,494 of 7,761 lines = 96.56%, above 90%. Logs lint.log, coverage.log, lint-retry.log, coverage-retry.log and retry-results.txt preserve the attempts.

The final documented subshell route was extracted verbatim with the provider path substituted to the accepted checkout. See documented-route.sh, verify-documented-route.sh and documented-route.log for the actual execution and parent environment checks. The block exited 0 on dbd4879 with metadata/tree, fmt, workspace tests, make lint/docs/coverage-check and exact 1.91.0 workspace tests passing. Scratch /private/tmp/tmp.aWa2s73ZNB; metadata resolves the exact provider manifest. Parent PATH, CARGO_HOME and CARGO_TARGET_DIR were equal before and after. See documented-route-result.txt and documented-metadata-check.log.

Baseline and candidate CLI commands `cargo run -p music-comp-mt-cli --locked --` with `oth identify D3 A3 G4 C5`, `oth identify --midi 50,57,67,72`, `oth modes --orbit Q777`, and `oth verify` all exited 0 and their stdout diffs were empty. CLI verify reports known Q777/Q877 [2,2,3,5] collision, uniqueness did not pass, and fiber-mode PASS. Baseline and candidate outputs/errors are in scratch.

Initial clean unpatched make package-check exited 2 with sandbox DNS failure. Escalated online retry exited 2 with crates.io index reporting no matching package music-comp-discrete-maths. Final dbd4879 clean unpatched retry also exited 2 with the same missing-package error (Cargo 101). Logs unpatched-package.log, unpatched-online-package.log and final-unpatched.log preserve distinct observations. No registry release claim. Slice 04 owns joint staged package proof; release requires actual registry availability and regenerated release lock, unpatched native package verification and downstream installation under separate authority.

Metadata-projection.log identifies path+file provider ID, exact manifest path, source None, no provider dependencies, version 0.1.0 and actual direct mt dependency. Full metadata and isolated feature projections in clean-metadata.json and metadata-*.json; normal-tree.log and tree-*.log record full trees. lock-projection.log confirms only the intended lock delta. No global config or persistent wrapper.

## Row attestations

- S01 attested — source-diff.log, clean final HEAD and ten allowed paths, protected main untouched.
- S02 attested — metadata-projection.log, normal-tree.log, lock-projection.log and version-only manifest.
- S03 attested — ordered_string_gaps_preserve_parser_contract tests literal valid, wrap, equal, invalid, cardinality and non-sorted patterns.
- S04 attested — shared PcChord::cyclic_steps and checked conversions, both callers and old formula removal scan.
- S05 attested — independent clockwise walk checks 495 sets, 24 permutations each for ChordScale and 495 for the private mode path.
- S06 attested — range-before-duplicate, cardinality and strict valid/corrupt Serde tests for PcChord, ChordScale and OthMode.
- S07 attested — existing 14-orbit/52-mode and Q777/Q686 tests plus exact collision and fiber checks pass.
- S08 attested — four baseline/candidate CLI outputs identical, including both D-bass forms and verify's explicit negative control.
- S09 attested — all stable/MSRV matrix checks and native lint/docs/coverage pass after isolated-home retry; original failures retained.
- S10 attested — final unpatched package gate fails on missing registry provider. Staging proof and release remain separate.
- S11 attested — final development doc gives exact provider and disposable shell route, provenance and removal scans above. One doc refinement preserved.
- S12 attested — this report and scratch inventory preserve intake, attempted checks, exact pair and scope. CDC owns independent review and retrospective.

## Scope reconciliation and handoff

Original Slice 02 ordered chord and canonical OTH migration delivered, two mathematical operations and three original production sites. Slice 03 owns next provider prefix/rotation work, Slice 04 owns scale and remaining OTH adoption and staged package proof. Later arcs remain outside current authority. No remote action, publication, source owner main or planning edits. CDC to independently reproduce final candidate and integrate this report and retrospective; manager owns fresh arc composition.

Scratch inventory includes this report, refinement01-intake.md, provenance.log, use-sites.log, removal-scan.log, source-diff.log, metadata and lock projections, baseline/candidate CLI outputs and diffs, all gate logs and commands, failed attempts, isolated patch/home, and documented route scripts and log. No durable supporting artifact needed beyond source documentation and planning close.

## CDC integration and bubble-up to the arc

Integrated by CDC `/root/cdc` on 2026-12-22 from CC's attributed temporary return; all CC attestations above are preserved. See [independent acceptance](cdc-verification.md) and separate [retrospective](cdc-retrospective.md).

The accepted source pair is provider `cf645966426b5dd5fd81d038263c5b50729db2e5` plus adopter `dbd48798122e05040bf69a40ab383f2eb416f09f`. All twelve slice rows are reproduced. Two operations now serve three former production computation sites. No algorithm, error/public shape, licence or source-scope omission found. The author-supplied Cargo wrapper failed nested subprocesses; one documented refinement established the correct disposable-home subshell route. Native unpatched packaging still fails because the provider is absent from crates.io; this is a pending release gate, not an accepted package/release result. Final staged package proof remains with Slice 04.

**What worked.** Shared private invariant ownership kept byte-sized infallible musical APIs intact. Independent 495-set and 11880-permutation tests constrained both original OTH paths. Exact CLI parity retained the intentional multiset failure rather than turning it into universal verification success.

**Arc-plan finding.** The package development mechanism changes from wrapper-only to scoped disposable CARGO_HOME for nested tools. This is an implementation-route correction within the approved explicit-local-patch contract; capability, four-slice structure and authority endpoint remain unchanged. Later slices must use the reproduced route and preserve distinct failed attempts. Source algorithm work is complete for this slice; no hidden deferment.
