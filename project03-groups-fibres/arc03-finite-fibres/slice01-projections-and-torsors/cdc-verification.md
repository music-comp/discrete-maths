# Slice01 independent CDC verification

Author: the designated Sol High slice CDC/reviewer context, `/root/sol_fibre`, separate from the Luna High implementing context and the coordinating chat. Review date: 27 December 2026. Workflow: Operator-authorised local Autonomous Mode for Project03 Arc03. This reviewer changed only reviewer-owned scratch material, implemented no production repair, and made no canonical planning writes, commits, remote changes or integration.

## Verdict and exact state

The final candidate is accepted for local integration. S1–S6 are independently reproduced at `1e9b57e9ffb20c70e7bbccee7f160e657bbe03ff`, tree `c340a164c4c2726898935636e1c626fc4ef9ad5a`, in the clean immutable snapshot `/private/tmp/dmfibre.GFPMJ7kQ/checked2`. Its initial implementation was `b4723c38ff432e807f7d4057ea9490179399fb91`, tree `91d67e4bf83480014ce4c14a8812247e12874189`, on baseline `e1fee0fc3559f1e62af88a8842e66174b1624f3b`.

No blocking finding remains in the reviewed source/package scope. The coordinator still owns canonical integration, durable placement of this record and evidence, ledger closure, and the separate fresh-context arc composition gate. This candidate verdict is not an assertion that those later gates have already occurred.

The reviewed assignment is `cc-prompt.md` plus preserved `cc-prompt-iteration01.md`. I read the initial arc/slice plans and ledgers, the final assignment history, both repository AGENTS.md files, the complete five-file change, neighbouring `PermutationGroup`/`FiniteAction` contracts, the implementer handoff including Correction 01, and the source of the Rust matrix and real mt-rs client. The final correction changes exactly two Boolean test assertions to equivalent `is_none_or` expressions; no acceptance criterion or production implementation changed.

## Reproduced ledger walk

| Row | Independent disposition | Evidence and interpretation |
|---|---|---|
| S1 | Reproduced | The repository's finite enumeration passed on both compilers in debug and release. The separately authored packaged client checked 434 projections for 0–3 base points and 0–5 states against directly constructed inverse images. It checked global input order, total project lookups, unknown versus empty fibres, invalid states/images, empty and uneven fibres, and a sparse `usize::MAX` base without a base-sized allocation. |
| S2 | Reproduced | Repository enumeration and explicit typed-error tests passed. The independent client exhaustively supplied section candidates including invalid global IDs and accepted exactly 856 valid sections, checking the exact borrowed projection, supplied order, deterministic first member, holes, wrong length, empty→empty and invalid membership. Source inspection confirms length precedes per-state/membership validation. |
| S3 | Reproduced | Public packaged checks reject an invalid base, empty carrier, mismatched action degree, nontransitive action and transitive non-free C4→C2 quotient. The quotient retains all four source elements while its two-element image is regular. Trivial singletons and regular C4 and S3 actions pass. The source correctly uses full orbit plus source-group order, with the orbit–stabiliser argument documented. |
| S4 | Reproduced | The independent S3 oracle uses a fixed six-permutation table and explicit array composition/inversion rather than `Permutation::compose` or implementation witnesses to derive expectations. All 216 triples, all source/destination pairs and origins, interleaved global IDs, reconstruction, reversed-order traps, origin right-multiplication traps and a relabelled local carrier passed. Invalid global IDs and foreign elements, including same-degree nonmembers, reject. Returned labels are the original source-group permutations. Repository typed-error and precedence cases also passed. |
| S5 | Reproduced | The actual registered-step musical test passed on both compilers in debug/release: opening `[48,55,62,69]`, both midpoint arrivals, separate quintal/quartal seeds, common-octave equivalence, independent-octave distinction and rejection of the nontransitive union. The packaged real mt-rs client additionally passed all 228 pitch sets / 456 family fibres / 1,824 selected states, 7,296 relative motions and 29,184 origin checks, with midpoint +1 and reverse +3. This is musical client policy outside the general library. |
| S6 | Reproduced | Both complete source and distribution matrices passed at the final pin, with warning-denied Clippy and rustdoc, full debug/release tests, package listing/creation/verification, actual unpacked-package build and 23 packaged README doctests. The separately authored public client passed against each unpacked package through Cargo. The complete source diff passed `git diff --check` and the pinned checkout remained clean. |

There are six original ledger rows and all six are accounted for. There is no deferral or no-op in the candidate delivery.

## Commands and durable evidence

The commands were executed personally by this reviewer, rather than accepted from the implementer's report. Toolchain identities were checked directly: `rustc 1.101.0 (4fe83d837 2026-12-22)` with `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current`, and `rustc 1.91.0 (f8297e351 2025-10-28)` with `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup`.

For each compiler, the coordinator-authored Rust `matrix` executable was run against `checked2` with separate targets under `sol/final-stable` and `sol/final-msrv`. I inspected that runner before execution. It runs:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets --all-features -- -D warnings`
- `cargo test --locked --all-features`
- `cargo test --locked --release --all-features`
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features`
- `cargo package --locked --list` and `cargo package --locked`
- Extraction of the actual `.crate`, byte comparison of ten key packaged source/test/documentation/provenance files with the pin, and `cargo build --locked --offline` from that extraction
- A separate Cargo client depending on the unpacked package and actual mt-rs source; Cargo lockfile generation and dependency-tree inspection; all packaged README doctests; the actual catalogue run

The mt-rs export is version 0.8.0 at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`, independently confirmed with `git get-tar-commit-id` on the supplied `mt.tar`. Cargo resolved the actual dependencies; no manual `--extern` substitution or mocked dependency was used.

Reviewer scratch evidence, to be preserved in the owning slice's `artifacts/` by the coordinator:

| File in `/private/tmp/dmfibre.GFPMJ7kQ/sol/` | Purpose |
|---|---|
| `final-stable.log`, `final-msrv.log` | Exact native commands, complete output and successful status of both source/package/README/catalogue matrices |
| `independent.rs` | Separately authored exhaustive and nonabelian public-API oracle |
| `independent-stable.log`, `independent-msrv.log` | Successful runs of that oracle against the actual unpacked package on each compiler |
| `run-independent.rs` | Reusable Rust-only Cargo client setup and invocation; accepts package path, client scratch and independent Rust source as arguments |
| `capture.rs` | Rust-only native-command evidence capture; accepts log path, executable and arguments |

The matrix source and `catalogue.rs` are coordinator-authored supporting checks under `/private/tmp/dmfibre.GFPMJ7kQ/`, not additional library source. Their execution is independently reproduced here. Package archives and private target directories are scratch build outputs rather than required durable source artifacts.

## Findings and boundary analysis

The sparse projection stores only occupied fibres and appends state IDs while scanning the original input. The section borrows the exact projection and owns only the selected IDs. Torsor construction validates before using witnesses, borrows the existing checked action, and converts global IDs by binary search in the ascending fibre list. No new dependency, music-specific type, graph representation, older API alteration or mutable query state was introduced. The five changed paths are exactly the authorised export, implementation, tests, README and CI file. CI retains previous release targets and adds `fibres`.

The internal `expect` calls are guarded invariants of already checked nonempty actions, valid local indices and transitivity; they are not failure paths reachable by malformed external input under the public types. The README/rustdoc use `unwrap` inside fixed valid musical fixture transformations. That is a possible future example-style improvement under API-20; the executed fixtures establish no runtime correctness defect, and no correction is required for this acceptance.

Correction 01 disposes of the coordinator-reported Rust 1.91 Clippy failure on the initial candidate. I inspected the exact two-line delta and reproduced complete fresh matrices and independent probes on the replacement pin; no earlier pass was relabelled as a final-pin execution. The initial failed candidate and prompt remain identifiable in the existing records.

## Bubble-up to Arc03

The candidate delivers the assigned query chain: global state→base→ordered fibre→chosen representative→unique source-group motion→global reconstruction. It preserves the distinction between choosing one family and taking a nontransitive union. The real packaged musical client demonstrates both family conventions and a change of origin with physically reconstructed voicings.

No new scope, sequencing change or structural arc-plan amendment is required by this review. The source-group regularity condition and the difference between intrinsic relative motion and origin-dependent coordinates were anticipated in the contract and are now tested. Scope-as-delivered matches scope-as-specified for all six slice rows. Integration on the canonical release branch and the separate arc composition review remain explicit next gates, not silent drops. The coordinator should preserve this attributed record, the final implementer handoff and Correction 01 history before closing the canonical slice ledger.
