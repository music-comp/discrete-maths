# Slice01 CC handoff

## Pin and scope

Commit `9650d59878008cd2d9f10ef606453260025c14fe`, tree `cf41c7018cec47eadfc872619dce90ec4de8444f`. Candidate clean on release/0.2.x, no remotes. Base `9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065`.

## Intake and contract

Read candidate and planning AGENTS.md, slice and arc plans and ledgers, project plan and ledger, and Arc04 coordinating retrospective. Inspected Graph CSR and edge ordering, Connection walk convention, README, CI, Cargo manifest and installed petgraph 0.8.3 Bfs traversal implementation. Applied collaboration-framework and rust-guidelines. Project plan Gauge and cycles and GF07–09 distinguish signed integral edge counts from ordered rooted walks; Slice01 delivers GF07 primitives only. The graph-theory chord is a nonforest edge. Bfs::next discovers neighbours in CSR order, so record first discoveries before advancing it and retain its map across components. Graph::edges defines the shared lexicographic orientation and ordering. Walk destinations exclude the start, following Connection. No contract conflict identified.

## Changes

`src/graph.rs` exports the new types. `src/graph/cycles.rs` borrows Graph, stores roots, parents, forest and chords, produces rooted walks on demand and solves circulations by reverse forest elimination using i128 intermediates. `tests/cycles.rs` covers disconnected triangles, shared stems, alternate roots, isolated vertices, empty graphs, invalid queries, repeated and reversed walks, signed limits, cancellation and a 30,000-vertex graph. `README.md` adds a runnable chord-map example. `.github/workflows/ci.yml` adds the release cycles test.

## Commands and results

With `CARGO_TARGET_DIR=/private/tmp/dmcycles.ZZvUqXl0/target-stable` and `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current`, Cargo `+stable` passed `fmt --all -- --check`, `clippy --locked --all-targets --all-features -- -D warnings`, `test --locked --all-features`, `test --locked --release --test cycles`, and `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features`. Full test output is in `stable-tests.log`.

With `CARGO_TARGET_DIR=/private/tmp/dmcycles.ZZvUqXl0/target-msrv` and `RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup`, Cargo `+1.91.0` passed the same commands. Full test output is in `msrv-tests.log`.

`git diff --cached --check` passed. Staged inventory was precisely the five paths above. Initial Clippy reported a collapsible conditional, corrected before the final gates. The alternate-root test initially used the wrong chord index, corrected against graph edge ordering before the final gates.

## Proposed ledger dispositions

- S1 proposed met by forest, roots, alternate-root, isolate and empty tests.
- S2 proposed met by exact rooted walks, shared stems and unit coordinate tests.
- S3 proposed met by signed walk, boundary, length and invalid-input tests.
- S4 proposed met by wide arithmetic, cancellation and overflow tests.
- S5 proposed met by iterative deep graph test and full existing test suites.
- S6 proposed pending independent packaged catalogue, archive and README execution on both compilers. Reviewers own those checks.

## Bubble-up

The implementation retains the full root-to-chord stems for later noncommuting transport. Signed edge counts determine circulation coordinates, and the ordered walk retains more information. No Slice02, canonical planning, remote, dependency or release changes were made. Independent review and acceptance remain outstanding.

## Integration and bubble-up · 27 December 2026

[Independent verification](cdc-verification.md) · [Slice retrospective](cdc-retrospective.md) · [Replay and musical evidence](artifacts/README.md)

Following independent acceptance the coordinator fast-forwarded the local release worktree to `9650d59878008cd2d9f10ef606453260025c14fe` with tree `cf41c7018cec47eadfc872619dce90ec4de8444f`. S1–S6 are accepted. The coordinator separately reproduced 104 tests per profile including 29 rustdoc tests and 25 packaged README examples on each compiler. The independent client passed 6,506 graph/root cases and 82,148 coefficient tuples per compiler. The catalogue client checked both sets of 373 generators and the original lap.

Durable evidence comprises matrix1.rs, catalogue1.rs, the original walk.txt fixture verified against the planning archive, independent.rs and the guide. Scratch build logs mentioned in the implementation handoff refer to the original temporary directory. No correctness issue remains. The number of nonzero signed turns changed from 58 to 46 between trees. The next slice must compare the actual groups, including conjugation at a different base, and retain traversal order for noncommuting examples. GF07 remains open for project-wide replay.
