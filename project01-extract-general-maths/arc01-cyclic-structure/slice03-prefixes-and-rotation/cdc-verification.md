# CDC independent verification · Slice 03

**Verdict — accepted 2026-12-22.** CDC `/root/cdc`, GPT-6.1 Sol High, independent of CC `/root/cc` GPT-6 Luna High. Initial assignment at planning `d03c097e5223ed0d075f2e7f9bc5c070fcf9dc3c`; no refinement. Provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314`, `release/0.1.x`, base `cf645966426b5dd5fd81d038263c5b50729db2e5`. Read-only adopter remains clean `dbd48798122e05040bf69a40ab383f2eb416f09f`. Exact six-file diff and all changed contents inspected; no CDC source repair.

## Independent reproduction

CDC scratch `/private/tmp/cdc-discrete-s03-qcgcy3dn`, distinct from CC `/private/tmp/discrete-maths-cc-s03-2jgKSvBU`. Regenerated the lock in an exact Git archive and compared byte-for-byte. On source, stable rustc/Cargo 1.95.0 passes fmt, warnings-denied all-target/all-feature Clippy, all-feature tests, release cyclic+sequence tests, explicit doctests, warnings-denied all-feature docs, package list and clean verified package. Exact 1.91.0 passes the same test/doc/package commands. Initial exact-MSRV fmt/Clippy attempts correctly reported components missing in the normal installed toolchain; retry using the manager's prepared `RUSTUP_HOME=/private/tmp/discrete-arc01.xXAbB7/rustup` passes both. Reported compiler remains rustc 1.91.0 (f8297e351). No source change or silent toolchain substitution. Commands/exits for the first matrix are in results.json and stable/msrv-*.log; component retries were separately observed.

All tests pass: five cyclic integration cases, three sequence integration cases and four doctests, on stable and exact MSRV; both release targets pass. The finite prefix test processes exactly 5461 words of lengths 0–6 over 0..3, checking each start against an independent u64 preceding-slice sum. Literal MAX/zero/empty/terminal distinctions exercise real overflow at the first affected output; implementation uses checked_add only before a following output. Existing cyclic code/tests, Cargo manifest/lock and both licence texts remain unchanged.

Fresh stable archive SHA256 `5c90f335ac0ff8a2e3c6e331afa0dd645864f20628516917fe3256cf61898523` agrees with CC's distinct observation. Exact 1.91.0 archive SHA256 `e6fff64f59a72871efd7ac59308c6a737238ce05dde47af4a2f12447ed01fd28` is recorded separately; Cargo versions need not emit identical archive bytes. Both have twelve members. All Rust sources/tests, README/NOTICE/LICENCE content and lock compare bytewise with source; Cargo.toml.orig matches source manifest. Each archive is independently extracted outside repositories and imported by its own standalone client, with metadata asserting that extracted manifest and dependency tree showing no provider dependencies.

For **each** archive/toolchain, four complete README Rust fences were extracted and wrapped as external main programs; all compile and run with no hidden rustdoc-only lines. A fifth joint binary imports both modules and checks original 16-pulse gap/reconstruction/equality/error examples, major/raw-zero prefixes, empty input and MAX terminal-overflow distinction. All lock generation and ten external binary runs pass. README preservation and new teaching route are thereby checked at actual use, not merely source presence.

The thirty-line CI workflow was read completely and parsed with installed Ruby YAML after optional Python PyYAML proved unavailable. Queries confirm contents:read, main/release push and pull_request triggers, Ubuntu stable/1.91.0 matrix, fmt/Clippy/all-feature tests/release targets/docs/list/verified-package commands and warnings denial. All command equivalents pass locally under both compilers, using the prepared MSRV components above. No hosted run, dispatch, publication or remote mutation occurred; local equivalence does not establish remote runner success.

## Row walk

| Row | Disposition / strength | Independent observation |
|---|---|---|
| S01 | done, reproduced | Clean exact pair; six permitted source files only; predecessor cyclic/manifests/lock/licence unchanged. |
| S02 | done, reproduced | Public slice-to-Vec Result/error surface, non-exhaustive typed output index, Error/Display and external imports match contract. |
| S03 | done, reproduced | Empty/zero/singleton/major/raw/MAX success cases, repeatability and source reuse pass; terminal input deliberately unadded. |
| S04 | done, reproduced | First overflow at output 2 and later 4 in debug/release; checked sum and complete-or-error semantics reviewed. |
| S05 | done, reproduced | All 5461 actual words and output lengths checked against wider independent sums. |
| S06 | done, reproduced | std rotation tests give 2/1/0 distinct words for repeated/uniform/empty inputs; empty guard prevents modulo zero; no provider wrapper. |
| S07 | done, reconciled | Four README fences run externally from each archive; four rustdoc tests and meaningful Errors docs pass; original note/rhythm explanations retained. |
| S08 | done, reconciled | Both clean verified archives, exact input-byte checks, hashes, normalized exports and metadata-constrained outside clients pass. |
| S09 | done, reproduced | Entire provider gates pass on named source; both compiler CI equivalents pass after disclosed MSRV component retry. |
| S10 | done, reproduced | Complete CI source structure/commands checked and local equivalents run; hosted job status explicitly unobserved. |
| S11 | done, reconciled | CC intake/close accounts for all rows; Tim van Cann's original running-sum commit `8e35eb6a029009118b9aa44ec9df750a88b8813e` and body independently inspected. Existing notices retained; SQ-PREFIX/SQ-ROTATE map and actual adoption owner recorded. |

## Scope/bubble-up check

Eleven opening rows, eleven CC attestations and eleven independent dispositions; no open/deferred/no-op slice row. No implementation defect, missing deliverable, artifact mismatch or weakened acceptance found. One optional missing PyYAML module and missing normal-MSRV tool components were verification-substrate limits, resolved without product changes. CC's mistaken optional plan.md read remains disclosed in its report. Scratch logs/archives/clients are temporary, and no durable supporting artifact was necessary.

The increment delivers raw prefixes and continuing CI source while preserving gaps and package independence. Slice 01's README watch item is fulfilled. Arc breakdown remains correct; update status/accepted identity only. Slice 04 must prove real Scale adoption, fixed closed-cycle OTH reconstruction, standard rotation delegation and final staged/extracted pair. Hosted CI and registry-dependent release gates remain pending; no local pass is represented as publication or remote CI. The manager's additional larger boundary probe is separate manager evidence, not this CDC run.
