# Slice01 CC proposed completion

Commit 9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065
Tree 2414042d1bdb9f9aa7c3daa3b757a7d93bd46550
Baseline 1e9b57e9ffb20c70e7bbccee7f160e657bbe03ff

## Intake and contract

Read the repository and planning AGENTS instructions, the assignment, slice and arc plans and ledgers, project GF05/GF06 and Fibres and transport, and the transport derivation. Inspected Graph CSR neighbours and arcs, Permutation, Projection, lib, README, Cargo and CI. Applied collaboration-framework and rust-guidelines. Graph supplies topology, Projection supplies ascending global IDs, and Permutation checks bijections and composes rightmost first. Connection checks exact directed coverage and inverse labels. Walks retain their base and endpoint, join checks the shared vertex, lift returns global IDs, and compare acts on target ranks. Empty fibres and disconnected size differences are allowed. No contract conflict found.

## Proposed row evidence

- S1: tests/transport.rs s1_checked_maps checks base count, malformed Permutation creation, invalid vertices, loops, nonedges, duplicate and missing arcs, wrong degree, unequal fibres and inconsistent inverse.
- S2: s2_sizes_and_boundaries covers empty graph, empty connected fibres, unequal component sizes, isolate, interleaved IDs and invalid indices.
- S3: s3_walk_order_and_joins checks literal noncommuting images [2,1,0] against the swapped order [0,2,1], identities, backtracking, repeats, joins and failed steps.
- S4: s4_lift_interleaved_ids checks global IDs, projection of every lifted state, inverse steps and failures after valid steps.
- S5: s5_target_comparison_and_music checks target map [2,0,1] against literal arrival pairs, reverse comparison, mismatched endpoints and identity labels. README and module rustdoc show C to G directly and via F with chosen voicing labels.
- S6: Rust 1.91.0 and 1.101.0 passed cargo fmt --all -- --check, cargo clippy --locked --all-targets --all-features -- -D warnings, cargo test --locked --all-features, cargo test --locked --release --test transport, and RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features. Both clean-pin cargo package --locked --list and cargo package --locked passed, each packaging 35 files. Packaged README executed 24 doctests on each compiler. MSRV used rustdoc with the packaged library, stable used a separate Cargo client with include_str! of the packaged README and a path dependency on the unpacked package. An initial direct stable rustdoc invocation could not locate crate dependencies under the newer Cargo artifact layout. The Cargo client resolved the issue. No source change was needed.

Logs in msrv.log, stable.log, msrv-package.log, stable-package.log and stable-client.log beside this report. Matrix commands used separate target-msrv and target-stable directories, CARGO_NET_OFFLINE=true, and the assigned rustup homes. The matrix package steps initially rejected the uncommitted tree; both clean-pin package runs succeeded after commit. The initial Clippy warning on a boolean expression was corrected before the successful matrices. git diff --check HEAD^ HEAD and git diff --cached --check passed. Working tree clean.

## File inventory

src/lib.rs exports transport. src/transport.rs contains the borrowed connection, typed errors, queries, costs and runnable rustdoc. tests/transport.rs covers S1–S5. README.md adds the runnable musical example. .github/workflows/ci.yml adds the transport release test. No dependencies, existing types, version or remote changes.

## Observations and bubble-up

The musical maps in the small example are deliberately chosen rank maps, with no claim of minimum voice motion. The coordinator's separate musical client supplies the GF05/GF06 reference checks. Please independently review the pinned commit and package, then reconcile the six rows and record acceptance in the canonical planning worktree. This report is proposed completion only.

## Local integration · 27 December 2026

The coordinator accepts [S1–S6](ledger.md) following the [separate review](cdc-verification.md). The canonical release branch advanced from `1e9b57e` by fast-forward to `9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065`, tree `2414042d1bdb9f9aa7c3daa3b757a7d93bd46550`. Only the five assigned paths changed. The coordinator independently reran the two clean compiler matrices, the independent probes, the catalogue check and the downstream mt-rs substitution. The precommit dirty-package guard required no source repair. All packaging evidence comes from the committed tree.

[Retrospective](cdc-retrospective.md) · [Reproduction and listening guide](artifacts/README.md). Durable artifacts include the package runner, the musical client, a byte-verified copy of the original walk, two independent Rust clients, the slice oracle runner and the Rust score and MIDI for *Two Doors*. The implementer’s references to adjacent logs concern the original scratch handoff in `/private/tmp/dmtransport.tAAzzX0r`. Scratch builds and transient logs are unnecessary for replay. The stable manual rustdoc attempt failed to resolve dependencies. The Cargo-based README clients reproduced all 24 examples on both toolchains.

## Bubble-up to Arc04

The new code uses Graph's petgraph-backed neighbours and arcs. It validates the maps supplied by a caller and folds them along a supplied walk, including repeated vertices. Composition should check the target convention P(first) ∘ P(second)⁻¹, the one-step comparison at every starting voicing and the separate physical register used in the music. No graph search, musical connection default or domain-specific types are included.
