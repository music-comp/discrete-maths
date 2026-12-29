# Arc04 local package checks

29 December 2026 · Coordinating reviewer · aarch64-apple-darwin

## Reproduce the builds

Use an isolated Cargo home containing only cached registry crates and index, offline mode, separate temporary targets and fresh output paths. The effective rustc and Cargo versions were 1.95.0 (stable) and 1.91.0 (minimum). For the latter a temporary copy of the installed toolchain provided the matching Clippy and rustfmt components. All overrides stayed outside the release trees.

Use a scratch copy of the [Arc01 Rust runner and its Cargo files](../../arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/README.md). In the copy, change the provider extraction directory literal from `music-comp-discrete-maths-0.1.0` to `music-comp-discrete-maths-0.2.0`. Leave the historical original intact. Compile with Cargo offline and locked. Set RUSTUP_TOOLCHAIN explicitly for all children. Supply absolute paths in place of the names below.

```text
replay DM_OUT provider DM_SOURCE D_PROBE
replay MT_OUT consumer MT_SOURCE UNPACKED_STABLE_DM M_PROBE
```

Use the [D3 external client](../../arc03-explicit-periodic-grids/artifacts/d-probe.rs) and the mt-rs planning tree’s `project10-harmonics/arc03-comparison-and-pure-fifths/artifacts/m-probe.rs`. Both consumer runs use the same stable maths extraction. The runner verifies the compiler and committed source, clones locally, checks formatting, locked Clippy across all targets and features, debug and release suites, and rustdoc. Clippy and rustdoc deny warnings. It compares every packaged src file and the README with the checkout, and runs the README as a separate crate’s doctests.

## discrete-maths

Release 0.2.x at `39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b`, tree `28160b55101ee472dcef97c00a85d118a9209842`. Native locked package builds passed. Each compiler ran 157 tests including 43 doctests per profile and 33 external README tests. The D3 client retained 11,630 D1 integer witnesses, 4,520 equal-division queries and 4,191 explicit grid queries. The extracted Four Returns test and example passed on both compilers with 9,600 directed voicing checks each.

| Toolchain | Local .crate SHA-256 |
|---|---|
| 1.95.0 | `45903683665bab2d6f9980df79b2c55404eac1d16a8df15f4e79f40d64b57cab` |
| 1.91.0 | `1e46b945d96e36801b817af69776e998c7ae90e2773dc437de1329648d45e9dd` |

The extracted directories compared byte-for-byte equal. Stable cargo-llvm-cov 0.6.21 with `--locked --workspace --all-features --summary-only` reported 329 missed lines of 3,212 (89.76%), compared with 329 of 3,206 (89.74%) at c422800 using the same tools. The 90% threshold applies to mt-rs.

## mt-rs

Release 0.9.x at `ebcfa3d37d8c8bf7e148528771101d67af4806c1`, tree `5516a2a0f1151efe7588bb4d28531382c5ec4c21`. The staged library and CLI manifests still say 0.8.0. They cannot be published at those versions. The runner used `cargo package --allow-dirty --no-verify` in temporary detached clones because 0.2.0 is unpublished. It installed the extracted CLI against the extracted library and provider with local overrides and checked the manifest paths in Cargo metadata. Both trees contained one effective maths package. Archives unpacked identically between compilers.

| Compiler | mt library SHA-256 | CLI SHA-256 |
|---|---|---|
| 1.95.0 | `7484bdb6d1ef9e7b82ecebd654718e5211fb2039c5ff1d4072abe6aed748138e` | `16dc936b75df31e41d80157d7f69403c6f55438ab477f2e4fbb9e501d00d313e` |
| 1.91.0 | `00ddefacc5ae7aacb1373fc5325f2d7755128b67c25ae87c19e5918499379f73` | `49bd3090b400c5808e946146faad922422e88c6cd8a65b643b7b70eeae81f21a` |

Each compiler passed the following checks. Repeated profiles and configurations overlap.

| Check | Result |
|---|---|
| Workspace, all features | 1,183 debug and 1,183 release |
| Extra library unit runs, no defaults / MIDI / serde | 109 / 114 / 112 |
| Packaged README, external client | 34 doctests |
| Full library suites, default / MIDI / serde / both | 1,080 / 1,086 / 1,103 / 1,109 |
| Lint | All-target workspace default and all features, plus library without defaults, MIDI and serde separately, warnings denied |
| Example harnesses | Both passed on the source and the extracted library, and in release mode on the source |
| External harmonics consumer | 736 independent comparison rows and earlier reference pitch, MIDI, domain and endpoint checks |
| Installed CLI | Nine identical legacy outputs against 13b9dbec with c422800. Parsed table, Markdown and complete JSON, named and raw input, 415/432/440, all MIDI keys, 65,536 partials, error handling and broken pipe passed. |

The installed CLI checks used Project10 Arc03’s `m-run.rs`, `m-check.rs`, `d-oracle.rs` and `legacy-cli.rs` as described in its artifact README. Run the example tests explicitly. Ordinary workspace tests do not exercise the two example test harnesses.

```text
cargo test --locked -p music-comp-mt --example pure_fifths --example two_routes_to_e
cargo test --locked --release -p music-comp-mt --example pure_fifths --example two_routes_to_e
```

Follow the updated mt-rs staged development guide for a private maths override. A separate clone of each repository following that recipe reproduced the archive digest, inverse tree, all 1,183 workspace tests and three example runs. Project10's `examples.rs` independently parsed the packaged periodic and fifths demonstrations in debug and release. The five-line pure fifths output matched the pre-arc pair exactly (SHA-256 `3bd0826d02a8b9444fd81b36b2e3c4bce50a0277b4dbcf81ff1c6bdcc528ad6f`). [Two routes to E](two-routes.txt) gave identical bytes across both compilers and profiles.

### Musical cross-check

Repeat [the previous study](../../artifacts/harmonics-review/README.md) and [the twelve-root check](transpositions.rs) as separate edition 2024 binary targets with the unpacked mt library as a path dependency, a direct maths 0.2.0 dependency and the single stable extraction patched in the temporary parent. Both tools reproduced all 8,619 signed compositions and the same E5 result. Moving the starting pitch from C3 through B3 produced 24 open-voicing round trips and 12 comma comparisons per compiler. These are calculated comparisons against 12-EDO at A4 = 440 Hz.

### Coverage and boundaries

Stable `cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90 --ignore-filename-regex 'music-comp-discrete-maths-0[.]2[.]0/'` measured 97.01% line coverage across the two mt crates. Project11 Arc01’s Rust coverage checker independently assembled all 20 executed test suites and the CLI against the same LLVM profile (source.profdata exposed as workspace.profdata). It confirmed 305 missed lines of 10,209. The separate maths package has its own measurement above. All checks here are local. Registry replacement, hosted CI and publication remain separate.
