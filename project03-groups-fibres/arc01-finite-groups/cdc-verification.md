# Independent arc verification · Project03 Arc01

**Verdict: accept local Arc01 composition at the candidate below. A1–A4 are independently checked; no blocking or unresolved findings.**

Author: assigned fresh OpenAI Codex Sol High independent reviewer context `/root/sol_arc01`, separate from the slice reviewer `/root/sol01`, implementer and coordinating context. This is the Autonomous Mode arc gate, not project acceptance or publication authority. The coordinator owns canonical placement, ledger updates, the closing report and retrospective.

## Cutoff and scope

- Integrated source: `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.2.x`, commit `0a452fe4766fbbfa397cf54ee17af9196806f51b`, tree `3178e574a12514f44788735e4b33395b733f14e7`.
- Planning cutoff: `32788eb105f6c494a83b8fd1076f9a61733f02c5`, with the provisional arc closing report present locally and awaiting this decision.
- Baseline: `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae`. The five changed paths are the new group module, its export, group tests, README and CI. Existing implementation, manifest, lock, dependencies and package version are unchanged.
- Reference: mt-rs 0.8.0 at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`. Package clients used the supplied clean archive; the final downstream substitution independently created a new Git archive of that exact revision in this reviewer's scratch.
- Read project/arc plans, project/arc/child ledgers, child close, attributed slice verification and retrospective, arc close, all five changed files and retained matrix/catalogue probes. Reviewed actual source and executed checks; prior verdicts were not treated as new independent execution.

All new files and mutable builds are confined to `/private/tmp/dmgroups.E4KfaAGP/arc-review`. No canonical edits, index mutations, commits, pushes or delegated work. Source HEAD/tree were rechecked after execution; the source branch remained clean and `git diff --check` passed.

## Row decisions

| Row | Decision | Evidence and interpretation |
|---|---|---|
| A1 · Independent child close | done | Exactly one planned slice and one delivered slice. All six child criteria retain their original scope and independent acceptance at the same commit/tree. Checked the attributed slice verdict, row dispositions, close and retrospective against integrated source. No deferral, no-op, omitted slice or unresolved finding. Child exhaustive-oracle details remain attributed to the slice reviewer; this arc review separately reran the full shipped suites and composition below. |
| A2 · Pairing and pitch actions compose | done | Personally reran inspected coordinator-authored `matrix.rs`/`catalogue.rs` on both toolchains against fresh unpacked candidate packages and actual mt-rs. They matched all 5,472 T/I images, all 228 stabilisers, 14 orbits with histogram {6:2,12:6,24:6}, and 51,984 ordered witness queries. All nine pairing queries, the dihedral group of order eight's equality to the stabiliser, and I9 reversal passed. Separately authored `arc-probe.rs` generates T/I from two reflections, represents pairings as fixed-point-free involutions acted on by conjugation, carries actual catalogue sets through the existing `CyclicSet` API and applies returned witnesses directly to actual pitches. It passed 5,472 image comparisons and 51,984 ordered queries, including exactly 4,392 reachable witness applications, and recovered the 24/8/4/6 distinction plus I9. These are connected public-API computations, not counts copied from reports. |
| A3 · Distribution and compatibility | done | Both Cargo 1.101.0 and 1.91.0 matrices passed fmt, warning-denied all-target/all-feature Clippy, complete locked debug and release suites (77 tests including 23 rustdoc tests in each profile), warning-denied docs, package listing and package verification. Both archives contain 29 files; unpacked module, tests, README, notices and licence match source, and both VCS metadata files name the exact candidate. Both fresh clients passed all 19 unpacked README examples. Cargo trees distinguish the unpacked candidate from mt-rs's ordinary released registry dependency. Additionally created an exact pinned mt-rs archive and substituted the unpacked candidate via a scratch-only Cargo patch: the full stable workspace passed 1,131 tests across 11 summaries, with zero failed or ignored. CI explicitly includes release/0.2.x and groups while preserving prior gates. No reverse dependency or existing public definition changed. |
| A4 · Findings reach the project | done | The assembled close accurately carries the initial checked-allocation clarification, slot-versus-pitch transposition distinction and Cargo-resolved README procedure into the final evidence. No unaddressed technical finding or scope drop emerged. The project ledger deliberately leaves GF01/GF02 for replay against the eventual combined candidate; remaining five arcs and Duncan's project acceptance remain open. Enumeration and quadratic validation costs are stated honestly. No structural project-plan change is required by this arc. |

## Reproduction

The inspected Rust runner was compiled to `arc-review/matrix`. It was run twice with source path above, distinct `stable` and `msrv` scratch directories, supplied mt-rs archive and canonical `slice01-actions/artifacts/catalogue.rs`. Prefixes were:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current CARGO_TARGET_DIR=/private/tmp/dmgroups.E4KfaAGP/arc-review/stable/consumer-target
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 CARGO_TARGET_DIR=/private/tmp/dmgroups.E4KfaAGP/arc-review/msrv/consumer-target
```

Runner source checks use separate `stable/target` and `msrv/target` roots and offline locked Cargo. Client locks are generated offline before locked checks. Its release command runs all features, covering the exact CI release selection and additionally unit/rustdoc checks. Archive clients reside under `stable/client` and `msrv/client`; unpacked dependencies are under each `dist/music-comp-discrete-maths-0.1.0`.

The separately authored probe is `arc-review/arc-probe.rs`, manifest `arc-review/probe/Cargo.toml`. Final command, executed with the stable environment and `CARGO_TARGET_DIR=arc-review/probe-target`, was `cargo run --offline --locked`. The coordinator may preserve it as `slice01-actions/artifacts/arc-probe.rs`; any formatting or clarification of that copy must retain authorship.

For downstream compatibility, direct `git archive` created `arc-review/mt-99dfc2d.tar`, unpacked into `arc-review/mt-compat`. With stable and `CARGO_TARGET_DIR=arc-review/compat-target`, both commands used the identical scratch patch:

```text
cargo --config "patch.crates-io.music-comp-discrete-maths.path='/private/tmp/dmgroups.E4KfaAGP/arc-review/stable/dist/music-comp-discrete-maths-0.1.0'" tree --offline -p music-comp-mt --depth 1
cargo --config "patch.crates-io.music-comp-discrete-maths.path='/private/tmp/dmgroups.E4KfaAGP/arc-review/stable/dist/music-comp-discrete-maths-0.1.0'" test --offline --locked --workspace --all-features
```

The complete downstream test output is retained in `arc-review/compatibility-output.txt`. The first command resolved the candidate and updated only the disposable archive's lock; the second froze that resolution. All checks are local reproduction. No hosted CI run, platform-wide proof, version bump, publication, Arc02 work or project-level acceptance is claimed. The finite group/action module's documented materialisation and validation costs remain practical caller limits, not unresolved defects.
