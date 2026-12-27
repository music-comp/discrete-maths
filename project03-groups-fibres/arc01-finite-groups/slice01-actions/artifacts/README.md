# Reproduce the finite action gate

The tests in the crate derive pitch sets from 14 seed words. [catalogue.rs](catalogue.rs) instead asks the released mt-rs library for the legal sets, orbits and transformations. Its separate pairing calculation labels a partition by the partner of slot zero. XOR by a nonzero two-bit mask exchanges the members within each dyad. This gives a second way to compute the action, independent of sorting pairs in the README.

## Package and music

Use a clean discrete-maths checkout at `0a452fe4766fbbfa397cf54ee17af9196806f51b` and an mt-rs checkout at `99dfc2d3467dce4cdadc79dd3065912e9bc434d5`. Use absolute paths, a new writable output directory per run, Cargo's dependency cache including the released maths crate, tar and Rust with Clippy and rustfmt. Start from this artifact directory. Substitute actual checkout and scratch paths for the example paths.

```text
rustc --edition 2024 matrix.rs -o /tmp/arc01-matrix
env RUSTUP_TOOLCHAIN=1.91.0 /tmp/arc01-matrix /path/to/discrete-maths /tmp/arc01-msrv /path/to/mt-rs /path/to/artifacts/catalogue.rs
env RUSTUP_TOOLCHAIN=stable /tmp/arc01-matrix /path/to/discrete-maths /tmp/arc01-stable /path/to/mt-rs /path/to/artifacts/catalogue.rs
```

[matrix.rs](matrix.rs) expects this revision's package version 0.1.0. It checks formatting, Clippy, debug and optimised tests, rustdoc, packaging and the unpacked files, then compiles the packaged README and exercises the public API in a fresh client. The client uses the unpacked candidate directly. mt-rs resolves its ordinary registry dependency. Confirm both copies in `cargo tree`. The check uses an offline-generated client lock in scratch, so patch versions of unrelated transitive dependencies may vary with the cache.

The 1.91.0 and stable 1.101.0 runs each passed 77 tests including rustdoc in each profile and 19 README examples. The client matched all 5,472 T/I images, 51,984 witness queries, 228 stabilisers and 14 orbits. It verified all nine ordered pairing queries and the I₉ reversal. Direct rustdoc invocation with a hard-coded `target/debug/deps` search initially failed on 1.101.0 because dependencies were in separate build output directories. The retained runner lets Cargo resolve them. Both full runs passed with this method.

## Separate checks

For [independent.rs](independent.rs) use a scratch Rust 2024 crate with `music-comp-discrete-maths` as a path dependency on the exact source revision. Copy the file to `tests/independent.rs` and use `cargo test --offline --test independent`. See [Sol’s review](../cdc-verification.md).

A separate compatibility run used a disposable Git archive of mt-rs 0.8.0. In that copy only, use the same `--config` argument with both commands below. The first resolves the local dependency and updates the scratch lock. The second freezes the resolution for the suite.

```text
cargo --config "patch.crates-io.music-comp-discrete-maths.path='/path/to/discrete-maths'" tree --offline -p music-comp-mt --depth 1
cargo --config "patch.crates-io.music-comp-discrete-maths.path='/path/to/discrete-maths'" test --offline --locked --workspace --all-features
```

On stable 1.101.0, all 1,131 tests passed across 11 test summaries with zero ignored. This demonstrates compatibility of the local candidate. It leaves the published dependency and mt-rs sources untouched.

## Fresh composition check

[arc-probe.rs](arc-probe.rs) comes from the independent arc reviewer. It generates T/I with two reflections and models a pairing as an involution with no fixed point. A relabelling acts by conjugation. For every reachable chord it applies the returned witness to the original pitch classes and checks the actual target. The coordinator formatted the retained copy and added a separate count and assertion for successful queries to disambiguate the original summary. Both toolchains passed this copy.

After the matrix run, place it at `client/src/bin/arc-probe.rs` in that run’s output directory. From `client` run `cargo run --offline --locked --bin arc-probe`. Repeating the original client from that directory now requires `--bin actual-catalogue`. Of 51,984 ordered queries, 4,392 are reachable, counting self-pairs. The sum of squared orbit sizes gives the same total, 2 × 6² + 6 × 12² + 6 × 24².
