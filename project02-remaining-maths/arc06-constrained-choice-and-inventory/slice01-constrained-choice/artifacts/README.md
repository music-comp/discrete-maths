# Replaying Arc06 in Rust

[Results](results.md) · [Population](population.md) · [Operations](operations.md) · [Review](../cdc-verification.md)

The executable checks in this directory are Rust programs. They use Git and tar for immutable exports, local Cargo tools and the Rust compiler. The historical planning trees supply Rust clients and fixtures. No historical non-Rust program is run.

## Prepare

Use a fresh scratch directory with a copy of the .rs files here. Run the following direct commands there. Keep the executables beside the copied sources. Select one Rust toolchain consistently for rustc, Cargo and nested processes, e.g. via RUSTUP_TOOLCHAIN. The verified choices were 1.91.0, 1.95.0 and 1.101.0. Install Clippy and rustfmt. Coverage also requires cargo-llvm-cov and llvm-tools-preview. By default the programs seed isolated Cargo homes with just the index and cache from the user’s Cargo registry. Set REPLAY_ONLINE for a cold online run.

```text
rustc --edition 2021 -D warnings replay.rs
rustc --edition 2021 -D warnings examples.rs
rustc --edition 2021 -D warnings guides.rs
rustc --edition 2021 -D warnings inventory.rs
rustc --edition 2021 -D warnings returns.rs
rustc --edition 2021 -D warnings reconcile.rs
rustc --edition 2021 -D warnings diagnostics.rs
```

In the commands below replace DM and MT with absolute paths to the source worktrees containing the pinned Git objects. Replace DP and MP with the paths to their corresponding planning worktrees. Only new output directories are accepted by replay. Use separate output directories per toolchain. The same control directory can be compared to each candidate.

## Reproduce

```text
./replay baseline DM 0220731d96ba984ae447615925bac105fd734880 MT 3f873eb2b849ec1ae3678ae3febfdf7c19613aef DP MP baseline
./replay candidate DM 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae MT 09f777b32b39348d1e1c0659b973f0aad0865f9f DP MP candidate
./replay matrix DM 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae MT 09f777b32b39348d1e1c0659b973f0aad0865f9f DP MP matrix
./replay staged DM 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae MT 09f777b32b39348d1e1c0659b973f0aad0865f9f DP MP staged
./inventory DM 1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae MT 09f777b32b39348d1e1c0659b973f0aad0865f9f MP
./guides baseline/mt candidate/mt
./examples candidate
./returns baseline DP/artifacts/four-returns
./returns candidate DP/artifacts/four-returns
./reconcile baseline candidate
cmp candidate/choices.out staged/choices.out
cmp candidate/independent.out staged/independent.out
cmp candidate/cli.out staged/cli.out
```

Run staged on 1.91 and 1.95. Set COVERAGE=yes for matrix on 1.95 and inspect each separate coverage directory with the same compiler.

```text
./diagnostics matrix/provider-coverage
./diagnostics matrix/workspace-coverage
```

* [replay.rs](replay.rs) exports the source revisions, builds a temporary public consumer, runs the CLI and the earlier graph, dyad, geometry, movement and harmony clients. Full matrix mode runs locked formatting, lint, docs, feature tests and optimised provider integration tests. Staged mode edits only temporary manifests to co-package the local dependency, verifies the extracted bytes and runs the external consumers from those packages. The registry check uses a separate unchanged mt-rs archive with an empty Cargo home and the direct command `cargo package --workspace --all-features --locked`.
* [compare.rs](compare.rs) records ordered candidate layers, exact errors, low-register pair choices, real top-K cutoffs and distance profiles. [pivots.rs](pivots.rs) records ordered key and mode pairs. [oracle.rs](oracle.rs) checks the mathematics against independent enumerations and a graph recurrence. [reconcile.rs](reconcile.rs) checks the actual outputs. [examples.rs](examples.rs) executes 16 public README and guide examples. [guides.rs](guides.rs) compares all 67 source-line targets with the release baseline.
* [inventory.rs](inventory.rs) prints the complete Rust witness register. It checks commit coverage, inherited rows, earlier additions, manifest and licence identities. Interpret this together with [operations.md](operations.md). A file comparison alone cannot identify a mathematical boundary.
* [returns.rs](returns.rs) also generates When-F-moves.mid in each native result directory. To check the MIDI independently, copy DP/artifacts/four-returns/check into a scratch folder as check, put candidate/walk.out and candidate/Four-returns.mid beside check as walk.txt and Four-returns.mid, and copy [readback.rs](readback.rs) into check/src/bin. Use a separate unpatched Cargo home with the midly cache and run the following from the scratch folder.

```text
cargo run --locked --manifest-path check/Cargo.toml --bin check-oth-midi
cargo run --locked --manifest-path check/Cargo.toml --bin readback -- /absolute/path/to/candidate/When-F-moves.mid
```
