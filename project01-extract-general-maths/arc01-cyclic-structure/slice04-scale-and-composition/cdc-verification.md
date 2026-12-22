# CDC independent verification · Slice 04

**Verdict — accepted 2026-12-22.** Reviewer CDC `/root/cdc`, GPT-6.1 Sol High, independent of CC `/root/cc` GPT-6 Luna High. Initial assignment `arc01-cyclic-structure/slice04-scale-and-composition/cc-prompt.md` at planning `bfcd1f12db209fc8468eaf5b5f92c32c1705c65c`; no refinement. Provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314`, unchanged/read-only `release/0.1.x`. Adopter `f2e07bba0cd460184f3bd1da4ebb594b2edda131`, `project01/discrete-maths-arc01`, base `dbd48798122e05040bf69a40ab383f2eb416f09f`. Both clean before/after. Full five-file diff read; no CDC source repair.

## Independent source and behavior checks

CDC scratch `/private/tmp/cdc-discrete-s04-shrjozj3`, separate from CC `/private/tmp/discrete-maths-cc-s04-LCxxioyq` and manager runs. Source matches the detailed design: Scale borrows its validated stored recipe, widens it, obtains raw exclusive starts and checked-converts complete Interval values. OthMode uses the existing fixed-array inverse under four-positive-gaps/one-period invariants. Standard rotate_left replaces the manual loop. Invalid rotation validation remains first; constructors/private fields/Serde preserve the invariants and exact errors. No extra endpoint, sorting, public error/API change or implicit fallback.

All 3240 scale requests run, with 552 accepted and 2688 rejected, independently summed preceding slices in u16 and complete Interval comparison. Major and descending melodic/diatonic literals pass. Existing independent all-56 OTH test derives rotated arrays/prefixes without calling the provider inverse; 14 orbits and 52 distinct modes remain, with repeated rotation identity, literal Q777 table, invalid rotations, strict valid/corrupt wire and the intentional collision control. The retained 495-set/11880-permutation tests pass. Private rotate helper also checks usize::MAX without overflow. Actual production and quartal-module queries show no residual original gap/prefix/rotation loop at the migrated sites; quartal/modes delegates to the shared mode owner.

## Native matrix and documentation

With RUSTFLAGS=-D warnings and --locked, CDC separately passes four isolated library states on stable 1.95.0 and exact 1.91.0 (default/no-default, midi, serde, midi+serde), `matrix-results.json` and eight logs. The exact final committed development-document subshell was extracted with only the provider path substituted. It independently passes metadata/tree, fmt, workspace all-feature tests on stable and 1.91.0, make lint, make docs and make coverage-check; log `documented-route.log`, exit 0. Thus the complete ten-invocation compiler/feature matrix ran at this final pair. All-feature runs include 107 library units, 86 coverage-target tests, 768 integrations, 47 CLI units, 18 CLI integrations and 55 doctests. Parent CARGO_HOME, PATH and CARGO_TARGET_DIR are restored exactly. Documented metadata points to the intended source manifests.

Coverage is 7815 lines, 275 missed, **7540 covered = 96.48%**, above native 90%. Region/function populations are not substituted. Fresh unchanged-provider fmt, warnings-denied Clippy, all-feature tests, release cyclic+sequence tests, explicit doctests, 1.91.0 all-feature tests, warnings-denied docs, package list and verified clean package pass (`provider-results.json`). The same-source scratch lock generation/byte comparison from Slice 03 remains applicable: provider manifest/lock/source did not change. Hosted Linux/macOS Intel/Windows jobs were inspected as source only, never run or represented as passing.

## Candidate musical replay and CLI

Built the actual candidate/default-feature library with the explicit provider in an owned target. Compiled the unchanged research check-harmony.rs and transport.rs using that target's rlib and dependency directory; ran original check-orbits.py, render.py and strict reader copied with its original lock into scratch. All commands exit 0. Transport gives 228 vertices, 600 edges, 9600 directed checks and cycle rank 373. All 49 walk rows and the MIDI bytes equal the original fixtures; MIDI SHA256 `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0`. Strict reader confirms four voices with 13 attacks each, 52 total. Naming/graph probe retains 2016 generator/bass symbols, 5472 orders/1824 admitted, diameter 8 and centre size 54. The original archive was not edited. The manager's predecessor replay is separately attributed, not relabelled as CDC execution.

CDC rebuilt candidate CLI and compared both D-bass forms, Q777 modes, verify and C Ionian scale against pinned f56c915 outputs. Five stdout comparisons are byte-equal. The first four baseline outputs retain the applicable prior independent Slice 02 baseline; the fifth scale baseline was freshly built from the unchanged pinned Git archive. Verify still states that known multiset uniqueness did not pass while fiber verification passes.

## Fresh package and extracted proof

CDC inspected and ran the canonical CC-authored stage helper. Fresh stage `/private/tmp/discrete-maths-stage.nAZbh1ZI`, status exit 0, native package-check with normal read-only index access. Independently rechecked only the prescribed two staging manifest deltas, byte-identical source workspace lock, normalized registry-shaped dependency versions and unchanged package editions/MSRV. All three archives' source/test/data/README/notices are compared by the helper with their exact Git exports. Metadata for both client and CLI independently asserts the extracted provider and mt manifests, preventing published mt 0.7.2 from shadowing the candidate. The outside binary exercises raw/closed mathematics, rhythm, Scale and OTH. The helper's final subshell builds the exact archived adopter source and compares all four CLI outputs internally; CDC also compared the extracted outputs against her separately run source CLI, with all four byte-equal.

Paired archive SHA256s: provider `e0830c33371b839bb6e6c97344e742c2d719504ad886596969c76d99926483cf`; mt `5f76a4973037a7d6d30b18d815dd91d003909d083323ad54d0fb416d20d39f77`; CLI `515c27de7a5c22ce3eb8dd30a854802ffaa4e8fb119f39f8e39e861304f38c81`. Reading the original archive lock payloads, CDC independently confirms all three downstream checksum edges: mt→provider, CLI→mt and CLI→provider match these actual archives. Staged bytes are not claimed identical to the standalone provider archive because packaging metadata/context differs; required source bytes are compared explicitly.

The actual clean **unpatched** source make package-check with normal index access independently exits 2/Cargo 101, no matching provider. Log `unpatched-package.log`; this real release gate is not waived or called staged failure. CC's separate offline/DNS/missing-registry/offline-stage attempts are preserved in the attributed return. No publication or remote mutation occurred.

## Row walk

| Row | Disposition / strength | Independent observation |
|---|---|---|
| S01 | done, reproduced | Exact clean pair, five-file scope and unchanged provider/manifests/lock, reserved branches/index ownership. |
| S02 | done, reproduced | Raw Scale provider call, constructor/wire proof, literal directions and complete Interval metadata over all valid requests. |
| S03 | done, reproduced | Allocation-free inverse under four-positive-one-period law, exact Q777 starts and independent 56-request oracle; no manual prefix chain. |
| S04 | done, reproduced | std rotation and indexed 0/1/4/MAX oracle, unchanged dedup/rotation identity and mode totals. |
| S05 | done, reproduced | Complete 3240 = 552 valid + 2688 incompatible population, independent prefix values/full Interval equality and preserved existing note/wire tests. |
| S06 | done, reproduced | All prior canonical sets/permutations, mode/fiber/wire/negative controls and both D-bass CLI routes compose. |
| S07 | done, reproduced | Fresh full ten-run stable/MSRV matrix and native gates, 96.48% line coverage; provider checks above, with explicit same-source lock evidence retention. |
| S08 | done, reconciled | Actual-candidate archived probes, 9600 transports, original 49 rows/SMF bytes and all 52 strict-reader attacks. |
| S09 | done, reproduced | Actual final unpatched normal-index missing-provider failure labelled remaining release gate, separate from staged success. |
| S10 | done, reconciled | Three clean staged packages, exact deltas/lock, normalized manifests, source/notice checks and all three paired checksums. |
| S11 | done, reconciled | Both extracted paths in client/CLI metadata and full tree; fresh client and four source/extracted CLI comparisons pass. |
| S12 | done, reproduced | Stable operation families/use sites, original authors/history and residual/later-arc ownership checked; no original migrated production computations remain. |
| S13 | done, reproduced | Actual final documented block run with environment restoration; canonical helper read and executed, its four internal cmp checks confirmed, plus separately credited CDC CLI comparisons. |
| S14 | done, reproduced | Complete attributed intake/return, fourteen-row accounting, actual attempts, helper-only durable slice artifact, scope diff and retrospective. |

## Scope, retained evidence and bubble-up

Fourteen opening rows, fourteen CC attestations and fourteen independent dispositions. No open/deferred/no-op row. Source versions/editions/lock and musical contracts remain intact. CY-GAP/CY-STEPS evidence from Slice 02 applies only where unchanged, and final integrated tests were freshly run anyway. No real CC source edit after f2e07bb; initial borrow-check failure was corrected before that commit and is not a numbered refinement. CC's strict-reader patch-scope failure is an attempted-check observation, not a failed musical reader result; the isolated retry and independent CDC reader pass.

The final reusable helper is the sole durable slice artifact, copied verbatim with CC authorship. **CDC initially missed its final source-comparison subshell and incorrectly said CC had overstated its behavior.** The manager checked the immutable `032e516` blob; CDC re-read the final block and verified four successful cmp entries in `/private/tmp/discrete-maths-stage.nAZbh1ZI/run.log`. CC's statement was correct. The helper's internal comparisons and CDC's additional comparisons are separately credited. No source/helper defect or new execution was needed to correct this review account. The first exploratory search named nonexistent quartal/fiber.rs; repeated queries over the actual quartal directory and modes delegate resolved that scope.

Historical/current Rust populations were independently regenerated: H has 65 files (40 src, 7 examples, 18 tests); pinned and final mt each have 153 (70 library source, 3 CLI source, 7 examples, 72 library tests, 1 CLI test). These are denominators, not a claim of project-wide mathematical reconciliation. Arc 02–06 still own their approved remaining source families and P07–P16 remain open. Arc 01 scope and four-slice structure are fulfilled; no structural roadmap change needed. Arc composition needs the manager's final verdict, and no later arc starts automatically.
