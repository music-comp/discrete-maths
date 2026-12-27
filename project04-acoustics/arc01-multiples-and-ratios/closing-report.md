# Arc01 close · Multiples and exact ratios

27 December 2026 · Local acceptance by the coordinator after [independent composition](cdc-verification.md). [Plan](arc-plan.md) · [Ledger](ledger.md) · [Retrospective](cdc-retrospective.md)

## Capability and slice walk

[Slice01](slice01-multiples-and-ratios/closing-report.md) delivered the entire D1 increment. Its [review](slice01-multiples-and-ratios/cdc-verification.md) covers S1–S5. For a 110 Hz base the seventh multiple is 770 Hz. The separate exact operation returns 7/4 and carry 2 for 7/1. Multiplying by 2² recovers 7. A general period also works below its origin, as 3/4 reduces to 3/2 with carry −1 at period 2. The consumer needs no duplicated arithmetic.

## Exact pair for local review

| Input | Package | Commit | Tree |
|---|---|---|---|
| D1 · `feature/acoustics` | music-comp-discrete-maths 0.1.0 | `a5914c38efcb53fa9af9e041984ba71f25ebdd3f` | `0a430032d400bf6f4214227913150ffb62f4e36e` |
| M1 · `feature/harmonics` | music-comp-mt + music-comp-mt-cli 0.8.0 | `e4bae9d9682772cbe9a1b92d96c12d298082ca54` | `7282a0150645c1eb927b762a6f20f2cbc398eb33` |

Both consumer toolchains used the contents of the **same stable provider archive**, SHA-256 `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea`. The independent 1.91.0 build of D1 produced `9be042ed07201f1a3a2ae152c818df8ce6e713059fd8fe687793db51fe211e47`. Extracted trees matched. The packaged VCS record pins D1. The Rust runner checks resolved Cargo metadata in the consumer workspace and the staged command, including a single provider at the unpacked path. The staged command also selects the packaged mt-rs library. The dependency tree agrees.

Only the disposable environment has the override and regenerated lockfile. The runner used `cargo package --allow-dirty --no-verify` for mt-rs, compared extracted source and README bytes to the checkout, then compiled and exercised the extracted packages through external clients and an installed command. Both feature worktrees retain their original manifests, versions and lockfiles. The current registry provider lacks these APIs. This local result confers no hosted CI, publication or integration status.

The first baseline run labelled MSRV accidentally used stable. Sol identified the duplicate. Explicit 1.91.0 reruns passed on both unmodified release bases, then the runner checked both rustc and Cargo versions before each candidate run. Stable 1.101.0 and 1.91.0 each passed formatting, warning-denied Clippy and documentation, debug and release workspace tests, doctests and external README checks.

## Staged mt-rs archives

SHA-256 measured by the coordinator after building both packages from `e4bae9d9682772cbe9a1b92d96c12d298082ca54`. Each `.cargo_vcs_info.json` names the feature commit. Both commands used the stable provider pinned above.

| Cargo | music-comp-mt 0.8.0 | music-comp-mt-cli 0.8.0 |
|---|---|---|
| 1.101.0 | `3f8ce2c153f534d1f2121ebf87d093917103bae70f45f2421868f25c316f0975` | `8d63393248e35bc6dcf1ac388ca30fc01cdd2bf6981791e7c2bc81426cad1cfd` |
| 1.91.0 | `14b27a5b97741745213ca4f37903fed4192ebbeb3e08bb5666ad41967e342782` | `39f87b4016d5ec7e318ed2cdc93bd34ede2f6964730d557aeb2c730aef5ba46f` |

## Composition walk

- **A1.** One planned slice, one delivered. The five changed files add the module, export, tests, README and release-test selection. The arithmetic uses checked, cross-cancelled u64 products and u128 comparison. It adds no dependency. An intermediate that cannot fit is a documented error.
- **A2.** [Independent client](artifacts/d-probe.rs) and [slice witnesses](slice01-multiples-and-ratios/artifacts/README.md) exercise signed reconstruction, general and specialised reductions, ordering and extreme inputs. The lazy iterator handles the inclusive u32 upper boundary.
- **A3.** The actual staged pair preserved 330, 660 and 1,320 Hz at indices 3, 6 and 12, each with reduced ratio 3/2. See mt-rs planning `project10-harmonics/arc01-frequency-series/closing-report.md` for consumer evidence.
- **A4.** Both toolchains passed 80 tests including doctests per profile and 19 external README checks. The unfiltered stable workspace coverage run with cargo-llvm-cov 0.9.4 measured 93.63% of lines. The compiler correction and byte-level handoff are recorded above.

## Project follow-through

D1 delivered the planned capability without omissions. The [arc history](arc-plan.md#version-history) records the branch choice and slice close. Carry DA01–02 and the applicable parts of DA07–09 into the independent checkpoint. All project rows remain open for that review. Project04 remains open. D2 has no active assignment.

**Integration watch.** Project03 planning advanced to `a399b33` without changing the Project04 subtree. In a scratch clone, `git merge-tree --write-tree --name-only 9c5ac78 a5914c3` reported conflicts in `README.md` and `.github/workflows/ci.yml`. The module exports auto-merged. At integration, preserve the entire Project03 example sequence through Four Returns, insert the complete ratio example as its own section, and add `--test ratios` alongside the Project03 release test targets. Recheck the then-current branches and test the combined source. Neither release branch was changed.

## Retained composition client

The [Rust probe](artifacts/d-probe.rs) is the independent review copy. Pass its absolute path as the final argument of the provider invocation in the [replay guide](slice01-multiples-and-ratios/artifacts/README.md). Run the resulting `client` with `cargo run --offline --release --locked` to repeat in release. Use a new output directory per toolchain. The run uses the real packaged crate with an external dependency, so it also exercises the export surface.
