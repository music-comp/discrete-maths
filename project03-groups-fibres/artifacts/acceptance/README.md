# Project03 · Reproduce the acceptance checks

[Decision record](../../closing-report.md) · [Ledger](../../ledger.md) · [Assignment](assignment.md) · [CC submission and correction](cc-return.md) · [CDC verification](../../cdc-verification.md) · [Independent review](independent-review.md)

For a listening route, start with the [original score](../../../artifacts/four-returns/README.md), then try [Confluence](confluence.md) on the [octet MIDI](confluence.mid). The two files use different rhythms. The crate example needs only its own three bundled inputs. This directory also exercises earlier research clients and the mt-rs comparison, which need the planning history and an external mt-rs export.

## Inputs and identities

| Input | Identity |
|---|---|
| Candidate | `release/0.2.x` at `9c5ac78a19640b1cc5a3d558245a2349b178c81c`, tree `4ea2b93ae2221a6b2ed2dc4a7741196bcdfe539c` |
| Pre-acceptance planning | `7672de11def486227e39cec042c47ea9e92e08f4`, plus the acceptance files here |
| mt-rs | `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`, tree `74618262c8649eb656856eac8da0a26451c98f13` |
| Coordinator stable archive SHA-256 | `8216fb33ed5d79c4227281d02fb10a5f024cdb1daf32ae82aca12b11289f3507` |
| Coordinator 1.91.0 archive SHA-256 | `37cff36ed3c7c4436531d9f14693e8d7596f2aca88cd48fa8c5c4007efe3b94d` |
| Reviewed [GF11 client](composition.rs) SHA-256 | `6c29c50d44d94def33adcd2d437ca42c66287527d182d42a84d58fc3807d78be` |
| Original [Four Returns](../../../artifacts/four-returns/Four-returns.mid) SHA-256 | `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0` |
| [Confluence](confluence.mid) SHA-256 | `f28f494b3810863322111cc70b53733decb8c1825ca167ed7180c7dbbea07946` |

Both unpacked archives have 45 files, identical contents outside generated targets and the same VCS pin. Container digests differ. Identify this build by the commit and compare unpacked files. The manifest still declares 0.1.0.

## Play the shipped example

In the unpacked package, run `cargo run --locked --example four_returns`. The [original Rust MIDI reader](../../../artifacts/four-returns/check/src/main.rs) is a separate validation tool. The revised client also reads the MIDI directly, independently forming the expected event stream from its replay.

## Full replay

Use Rust 2024, rustfmt and Clippy on 1.91.0 and stable (1.101.0 here). The runners work offline with cached dependencies. Repeat with a fresh TMP for each compiler. Substitute absolute paths throughout. Use a clean checkout of the candidate for SOURCE and an exported copy of the pinned mt-rs tree for MT. PROJECT is [the Project03 directory](../../project-plan.md), HERE is this directory, FIRST and SECOND are the [search](../../arc06-lifted-search/slice01-lifted-search/artifacts/README.md) and [performance](../../arc06-lifted-search/slice02-four-returns/artifacts/README.md) artifact directories, and SCORE is the [original score directory](../../../artifacts/four-returns/README.md). Run each command under the selected toolchain.

```text
mkdir -p TMP/fixtures
cp FIRST/search.rs FIRST/catalogue.txt FIRST/walk.txt TMP/fixtures/
cp SCORE/Four-returns.mid TMP/fixtures/
cp -R SCORE/check TMP/fixtures/
rustc --edition 2024 --cfg performance FIRST/matrix.rs -o TMP/matrix
TMP/matrix SOURCE TMP/out MT TMP/fixtures/search.rs
rustc --edition 2024 HERE/suite.rs -o TMP/suite
TMP/suite PROJECT TMP/out/dist/music-comp-discrete-maths-0.1.0 MT TMP/replay
```

The [matrix](../../arc06-lifted-search/slice01-lifted-search/artifacts/matrix.rs) tests the source, packages it, builds the unpacked crate, compares the three inputs and performance, runs the existing score checker and executes README examples in a consumer. The [replay](suite.rs) generates a disposable external Cargo client. It keeps mt-rs on the same local maths provider, prints the inverse tree, runs Arc01’s six integration tests, then executes 28 programs. These include 20 previous mathematical clients, five earlier études, the independent [petgraph comparisons](graph-gap.rs), [GF11](composition.rs) and [Confluence](confluence.rs). Each program leaves a named log in TMP/replay. The original five study files and the octet must all match byte for byte. An optional `--cfg archive_only` on the suite build omits the three new clients.

To challenge the new MIDI check, run the following [negative control](negative.rs) after the full suite on each compiler, using the same build settings. It creates a private copy, verifies the original, moves just the final release on the first part one tick earlier while keeping the track length fixed, and verifies that restoring the copy restores success. Both compiler runs accepted the original, rejected the timing change (32,639 instead of 32,640) and accepted the restoration.

```text
cp HERE/negative.rs TMP/replay/src/bin/
cargo run --locked --offline --manifest-path TMP/replay/Cargo.toml --bin negative -- TMP/out/dist/music-comp-discrete-maths-0.1.0/examples/four_returns TMP/changed-copy
```

The reviewers’ reports preserve the actual scratch paths used during verification. Those paths are historical. The portable commands above cover the same clients. The independent reviewer’s [audit](gate/audit.rs), [public comparison](gate/check_public.rs), [probes](gate/replay_probes.rs) and [matrix capture](gate/capture_matrix.rs) preserve the specific invocations, including the original local directory layout. The CDC [runner](sol/replay_early.rs) and per-compiler summaries record the eleven focused checks. Full transient build logs are excluded.

For stable only, use a second disposable export MT2 without Git metadata. The [downstream runner](../../arc06-lifted-search/slice02-four-returns/artifacts/downstream.rs) allows a path patch to update its exported lockfile before checking locked metadata, the inverse tree and the workspace.

```text
rustc --edition 2024 SECOND/downstream.rs -o TMP/downstream
TMP/downstream MT2 TMP/out/dist/music-comp-discrete-maths-0.1.0
```

## Results on 27 December 2026

- Per compiler, 114 tests in debug, 114 in release including 31 rustdoc cases per profile, then 27 external README checks. Source and unpacked performances produced the same 563 bytes. The full replay finished with `Six group tests and 28 clients passed, all MIDI files match`. These totals overlap by design.
- The independent client used the action witness 18 → 27, compared the two lifts, checked all 373 fundamental walks against signed sums, obtained groups of orders four and one, changed frames and attained the 12-move lower bound. Replaying the composed route separately recovered 49 rows and 52 timed note pairs. Both the preserved reader and the revised client passed.
- The stable downstream run passed 1,131 tests with one path provider. The comparison clients share that provider. Independent pointwise, arithmetic and small-graph oracles check the underlying rules separately.
- The first combined replay tried to run the Arc01 test module as a binary. Routing it through Cargo’s test harness fixed that runner error. The original client submission left the third input to the separate reader. The independent reviewer caught this. The updated client reads all three inputs, and both reviewers rechecked it. Neither correction required changing the release.
