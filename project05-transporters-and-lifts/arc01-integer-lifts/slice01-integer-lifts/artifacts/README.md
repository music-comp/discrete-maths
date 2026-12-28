# Slice01 reproduction

[Assignment](../cc-prompt.md) · [Implementation intake](intake.md) · [Sol’s review](../cdc-verification.md) · [Arc01 music](../../artifacts/README.md)

On 28 December 2026 the coordinator checked a clean source tree at `6c1e5e83605718e84f576be82919a5a4945eb21e`, tree `b82254fd1678b39f1e38ebbdc472cc30ed142422`. All tests used external targets and offline Cargo caches. The manifest still says 0.1.0.

| Per compiler | Stable 1.101.0 | Minimum 1.91.0 |
|---|---|---|
| Formatting, Clippy, docs denying warnings, package list and package verification | Pass | Pass |
| Locked debug and release | 89 tests and 32 rustdoc examples each | 89 tests and 32 rustdoc examples each |
| Unpacked integration suite plus external README | 6 + 28 | 6 + 28 |
| Files in archive | 47 | 47 |
| SHA-256 of local .crate | `69558114cdd548d799b6f101b76c552e908bc44ed6c94f33fbc66f43eee603a8` | `42f0dc110533c85c04b573d7b73efdc6f8bf7e78a3933ed6b1758ac4aad9cbfb` |

The unpacked file trees matched byte for byte, excluding locally generated targets. The compressed files differed. Both contain the checked source, tests, example data, original manifest, README, licence, notice and VCS pin. The existing example produced the same 563 bytes as the [baseline](../../artifacts/performance.txt) from both source and both packages. Both external builds reproduced [the duet](../../artifacts/One-Floor-Higher.mid) byte for byte. SHA-256 is `593a5521fbe7fd98c5c505f8ae735af1bc0e3cefc7c2ab49fb07e029acc3fbda`.

## Replay

Use a clean checkout at the pin, rustfmt and Clippy for each toolchain, Cargo’s locked dependencies and midly 0.5.3 in the offline cache, and tar. From this folder set `SOURCE` to the absolute checkout path and `OUT` to an existing empty scratch directory with an absolute path. Build the [driver](matrix.rs) and run it with a new destination for each compiler.

```sh
rustc --edition 2024 matrix.rs -o "$OUT/matrix"
env RUSTUP_TOOLCHAIN=1.101.0 "$OUT/matrix" "$SOURCE" "$OUT/stable" "$(cd ../../artifacts && pwd)"
env RUSTUP_TOOLCHAIN=1.91.0 "$OUT/matrix" "$SOURCE" "$OUT/msrv" "$(cd ../../artifacts && pwd)"
cmp "$OUT/stable/One-Floor-Higher.mid" ../../artifacts/One-Floor-Higher.mid
cmp "$OUT/msrv/One-Floor-Higher.mid" ../../artifacts/One-Floor-Higher.mid
```

For the independent check use [Sol’s instructions](../cdc-verification.md), [driver](review-runner.rs), [public client](oracle.rs) and [literal arithmetic](reference.rs). The driver reads the latter two files beside its executable. Compile into scratch and copy both there.

## Downstream control

The coordinator exported mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` to disposable storage with `git archive` and ran the retained [downstream driver](../../../../project03-groups-fibres/arc06-lifted-search/slice02-four-returns/artifacts/downstream.rs) on stable. It allows Cargo to change only the export’s lockfile, checks a single maths provider from the unpacked directory, then runs the locked workspace with all features. All 1,131 tests across 11 suites passed, zero ignored. No consumer branch or dependency specification changed. This checks compatibility with the old manifest version. The later combined 0.2.0 handoff needs its own test.
