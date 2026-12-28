# CDC verification · Project05 Arc01 Slice01

**ACCEPT S1–S6** at source `6c1e5e83605718e84f576be82919a5a4945eb21e`, tree `b82254fd1678b39f1e38ebbdc472cc30ed142422`. No blocking findings or unresolved slice defects. This is independent slice verification, not the fresh arc composition review or permission to publish.

Reviewer: Sol, independent context `/root/sol05_lift`. Implementer: Luna, `/root/luna05_lift`; the coordinator owns Git and planning integration. Sol supplied design advice and review-only Rust clients, and made no production, repository, index, commit or remote changes. The governing assignment is `cc-prompt.md` at planning `89bcec24a8ace11b1da0720a74c200646c8dbb4f`; baseline is `9c5ac78a19640b1cc5a3d558245a2349b178c81c`.

## Reviewed scope and source

Read all five changed files completely, with the finite connection, permutation, projection, graph accessors, manifest and CI contracts around them: `src/transport/integer.rs` (351 lines), `tests/integer_lifts.rs` (323 lines), the new README section, the transport re-exports and explicit CI release-test addition. Read Luna's intake and original return plus the coordinator's reconciliation. The delivered operations follow the approved source-indexed law, rightmost-first products and inverse indexing at the arriving rank. Constructors preserve checked directed coverage and the finite connection's rank convention. Integer arithmetic uses checked `i64` operations; expected malformed inputs do not reach unchecked indexing. Finite operations, search, group enumeration, dependencies, edition and compiler floor are unchanged.

The implementation remains a small private transport submodule with explicit public exports. It borrows the validated finite connection and reuses its edge validation; it adds no graph backend, search queue or unbounded group closure. The README and public documentation distinguish global state IDs from local ranks and prefix coefficient representability from actual trace coordinates. Later comparison, frame changes and search remain in Arc03; complete transporters remain in Arc02.

## Independently reproduced evidence

Executed the actual crate from each immutable unpacked distribution, using separate reviewer-owned target directories and the existing offline dependency cache. Both compiler runs passed:

| Check | Stable | Rust 1.91.0 |
|---|---|---|
| `cargo fmt --all -- --check` | pass | pass |
| Locked all-target/all-feature Clippy, `-D warnings` | pass | pass |
| Locked all-feature tests in debug and release | pass; 89 unit/integration results and 32 doctests per profile | same |
| Locked all-feature documentation, `RUSTDOCFLAGS=-D warnings` | pass | pass |
| Packaged `four_returns` example | pass | pass |
| Fresh external client check and warning-denied Clippy | pass | pass |
| Independent public oracle in debug and release | pass | pass |
| Exact packaged README triangle in debug and release | pass | pass |

Actual toolchains were `rustc 1.101.0 (4fe83d837 2026-12-22)` / Cargo 1.101.0 and `rustc 1.91.0 (f8297e351 2025-10-28)` / Cargo 1.91.0, both `aarch64-apple-darwin`. Full command, cwd, home, target, output and exit evidence is in [stable log](artifacts/sol-stable.log) and [MSRV log](artifacts/sol-msrv.log). The final focused constructor-order additions passed both profiles on both compilers in [stable precedence log](artifacts/sol-stable-precedence.log) and [MSRV precedence log](artifacts/sol-msrv-precedence.log).

The independent oracle's expected results come from insertion-generated permutations, literal pointwise table application and `i128` reference arithmetic; it imports only the public packaged provider API. Every run reports:

```text
PASS maps=184 pairs=26578 triples=11692 points=268929 connections=63 traces=41049 boundary_cases=98
```

This includes every permutation and every `{-1,0,1}` source-offset vector for degrees 0 through 3, every ordered same-degree map pair, every triple through degree 2, and degree-3 triples covering every first map and all permutation families in the other positions. Generated connections exercise all walks of length at most four on their triangles. Additional fixtures cover a four-rank return, disconnected degrees 0/1/3, occupied and empty isolates, interleaved IDs and an empty graph. Boundary/error assertions supplement the counted one-rank arithmetic population.

## Six-row walk

| Row | Decision and evidence strength | Independently checked result |
|---|---|---|
| S1 | done · reproduced | The small-map population agrees with direct application, identity, noncommuting composition and target-indexed inversion. Associativity is checked only where all required intermediates are representable. Arity, degree and rank failures are typed. |
| S2 | done · reproduced | Invalid vertices, loops/nonedges, duplicates before arity, arity in input order, coverage in graph arc order and inverse consistency are exercised. Empty edges, disconnected component sizes and interleaved state IDs work. MIN in either direction is reported as overflow before inverse equality; missing coverage precedes inverse arithmetic. |
| S3 | done · reproduced | Step, walk and trace agree with independent playback and the actual finite `Connection::lift` after forgetting coordinates. Empty walks preserve states. Both triangle starts and orientations, repeated loops, reverse traces and every split of generated paths preserve the required order. Two-rank/two-lap and four-rank/four-lap returns add one and their reverse subtracts one. |
| S4 | done · reproduced | Both signed endpoints, negative shifts, MIN negation, addition/composition overflow and first-error order pass in debug and release. Zero-net backtracking from MAX fails on the first +1. A negative coordinate can traverse an unrepresentable prefix coefficient; a selected trace also succeeds when another rank overflows. Failures return no partial trace/map. |
| S5 | done · reproduced | A fresh external client composes only public operations. The exact packaged README block compiles and executes in both profiles on both compilers, including closing offsets `[0,1]`, two laps +1 and return by the reverse path. All 32 doctests pass. |
| S6 | done · reproduced | Both complete supported package matrices pass. All 47 package entries were inspected; the new submodule and test are included, example inputs and attribution are retained, and the explicit CI release list gains `integer_lifts` without losing targets. Archives map to the clean candidate and have identical payloads. |

Six opening rows and six closing dispositions were reconciled against the original prompt and coordinator draft. There is no omitted operation, reduced arithmetic guarantee, additional dependency or undisclosed deferral. The original CC return correctly described its results as provisional; the package and independent gates are now reproduced.

## Archive identity and preserved composition

Both `.cargo_vcs_info.json` files name the exact source commit above. Independently unpacked both archives again in reviewer scratch, compared their payloads byte for byte, and compared all shipped `src/`, `tests/`, `examples/`, `Cargo.toml.orig`, lockfile, README, licence and notice with `git archive` of that pin. All matched. The manifests retain version 0.1.0 and Rust 1.91.0 as scoped. The two archive digests differ while their 47-entry payloads agree:

| Producer | SHA-256 |
|---|---|
| Stable | `69558114cdd548d799b6f101b76c552e908bc44ed6c94f33fbc66f43eee603a8` |
| Rust 1.91.0 | `42f0dc110533c85c04b573d7b73efdc6f8bf7e78a3933ed6b1758ac4aad9cbfb` |

The shipped example independently runs unchanged and reports 9,600 directed voicing checks, the 12-move ascent and all 49 archived tuples, with bass C D G A C and final `[60,67,74,81]`. This protects the existing consumer behavior; it does not by itself prove that the new integer API supplies the entire musical composition. The separately assigned fresh arc review owns that integration result.

## Portable reproduction

Keep [oracle](artifacts/oracle.rs), [reference arithmetic](artifacts/reference.rs) and [Rust driver](artifacts/review-runner.rs) together. Compile the driver into a writable scratch directory containing those three source files. It creates its clients, extracted README source, inventories, logs and target directories alongside its executable. Pass an unpacked candidate and an installed Rust home whose default compiler is the requested version; use distinct labels. Dependencies must already be cached, as all Cargo work is offline. The driver seeds the external client's lockfile from the candidate, permits its first check to add that client's own package, then uses `--locked`.

The exact review invocations were:

```text
cd /private/tmp/dm05a1.gqK4wFLe/sol
RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current rustc --edition 2024 -D warnings review-runner.rs -o review-runner
./review-runner /private/tmp/dm05a1.gqK4wFLe/stable/dist/music-comp-discrete-maths-0.1.0 stable /private/tmp/dmgroups.E4KfaAGP/current
./review-runner /private/tmp/dm05a1.gqK4wFLe/msrv/dist/music-comp-discrete-maths-0.1.0 msrv /private/tmp/dmgroups.E4KfaAGP/rustup
```

The final `oracle.rs` additionally contains the reverse-MIN and constructor-precedence assertions run in the focused logs, so a new driver replay includes those assertions automatically. Archive identity was checked using `shasum -a 256`, fresh `tar` extraction, `git archive` of the source pin and complete payload comparisons.

## Limits and handoff

Evidence is local macOS package/source verification. Hosted CI, registry publication, version changes, release actions, mt-rs adoption and fresh Arc01 musical composition acceptance are separate gates. No such action or claim is included in this slice verdict. Carry the prefix-versus-coordinate distinction into the later bounded-search design. The coordinator can now record S1–S6 as independently accepted at the candidate and proceed to the required arc review.
