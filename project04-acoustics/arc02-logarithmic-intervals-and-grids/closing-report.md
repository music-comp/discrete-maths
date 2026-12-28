# Arc02 close · Logarithmic intervals and equal divisions

28 December 2026 · Local acceptance following [independent composition](cdc-verification.md). [Plan](arc-plan.md) · [Ledger](ledger.md) · [Retrospective](cdc-retrospective.md)

## What changed

[Slice01](slice01-logarithmic-intervals-and-grids/closing-report.md) supplied all three operations sought by DA03–05. The [review](slice01-logarithmic-intervals-and-grids/cdc-verification.md) records S1–S5. The existing positive multiples and integer period reductions still work independently. This increment adds signed log₂ distance, a checked equal-division grid and nearest-degree search with a signed index, value and residual. There are no pitch names, MIDI rules or new dependencies here.

At 145 Hz, the arithmetic midpoint of 100 and 200 would favour 100. Equal logarithmic distance lies at √20,000 ≈ 141.421 Hz, so the nearest level is 200. The negative residual tells the caller the sound is flat of that level. A grid with adjacent values 1 and 4 has an exactly representable boundary at 2. The rule selects 1 there and 4 at the very next larger float.

## Composition evidence

- **A1** · The [independent package client](artifacts/d-probe.rs) and both compiler replays verified the public contract, including non-octave periods, signed registers, extreme positive finite values and explicit numerical limits.
- **A2** · The three independent reviews approached the decision differently. The coordinator checked 945 boundary cases, 12,005 bounded searches and 2,046 adjacent-float intervals. The slice reviewer tested 40,975 bounded searches. The fresh paired reviewer ran 4,520 nearest cases per compiler. Only the represented levels enter the exact product decision. Ordinary transcendental calculations still round.
- **A3** · Both staged consumer builds resolved the identical stable provider extraction. The musical checks traversed the actual provider, packaged mt-rs library and installed CLI. At 110 Hz, the seventh multiple is exactly 770 Hz. Its octave reduction is 7/4, its nearest A440 grid level is G5 and its signed residual is approximately −31.174094 cents.
- **A4** · Rust 1.91.0 and stable 1.101.0 each passed 196 test executions including 20 external README examples, plus formatting, warning-denied Clippy and documentation, packaging and the public clients. Stable line coverage measured 93.46% overall and 92.09% in the new module. Reuse the [Arc01 package driver](../arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/README.md) with the pins below and this arc’s client.

## Candidates and provenance

| Component | Branch | Commit | Tree |
|---|---|---|---|
| D2 · music-comp-discrete-maths 0.1.0 | `feature/acoustics` | `a9aa43126ba695fe7c2289e331c64f2a5840ec24` | `f706cf7a7ba8cec8add260b3ec794960b10f74a1` |
| M2 · music-comp-mt and music-comp-mt-cli 0.8.0 | `feature/harmonics` | `04e9fb758e9647a7d16e7024752ee60ddb503359` | `4638ae44a7f1f9c7077733bee95d4a70a31bb1f1` |

Both consumer builds use the **same extracted stable D2 archive**. The coordinator’s fresh clone of the provider also reproduced that archive byte for byte. The independently packaged 1.91.0 copies have different archive digests and matching extracted files. Each package’s VCS record identifies the owning commit.

| SHA-256 | Rust 1.101.0 | Rust 1.91.0 |
|---|---|---|
| discrete-maths | `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408` | `c8fb3dd0e9ad57fd3d649495de5f4f0246d0f33c1d4ed37439960bd57f70ffa6` |
| mt | `3be6d089274089c4322f7f7f7659fc26af4b431fd3973c2b0d3859c94f6421ba` | `31e5e840874c1eb959289e657bd413f2b6c860e2d0283366b72d5248997aa80d` |
| mt-cli | `8d8e07feb244cf4eead2cc6fecbcc70bdf6f8e4d81d0b604e6ed377284bd7238` | `82e3e0d108f5271e9376ffead6f1d5475997b6a0cfb65817238e3c3d7d286500` |

The Cargo override and lockfile refresh were confined to disposable workspaces. The package runner used `cargo package --allow-dirty --no-verify` for the staged consumer, checked source and README contents, then built the extracted packages for external Rust clients and installed command tests. Locked metadata and dependency trees for the workspace and staged installation identified one selected provider. Release versions, canonical lockfiles and the registry dependency are unchanged. Only the CLI now explicitly enables the library’s existing MIDI feature alongside serde. The feature-only CI file points to D2 for a future provider-first push. The released registry crate lacks the new operations.

## Scope and carry-forward

The Arc01 pushes and feature CI setup preceded this work. [Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52332336715) passed at `a5abb64`. [Consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52334623385) at `bac5287` passed Linux, Rust 1.91.0, Windows, lint, documentation and coverage. The [original Intel job](https://github.com/music-comp/mt-rs/actions/runs/52332445980) could not acquire a runner. The feature-only fallback tests both Apple Silicon and x86-64 on macOS 26. Duncan authorised local progress while the hosted Mac job was retried. GitHub cancelled all three macOS 26 attempts before assignment, citing hosted runner capacity. The [last job](https://github.com/music-comp/mt-rs/actions/runs/52334623385/job/161881855501) never ran. The consumer workflow is red. Retry on the same push when capacity returns.

The coordinator separately ran all five suites on that exact pushed consumer commit locally for both architectures, using the feature CI provider pin. On each architecture the all-features workspace passed 1,137 tests, default library 1,041, MIDI 1,047, serde 1,063 and combined 1,069. This evidence covers the pushed Arc01 code. Planning has no CI. The pushed planning baselines `be9ee6f` and `2258d9d` were subsequently advanced by independent planning work. The Arc02 commits remain local.

Project04 remains open. D3’s explicit grids and the DA10 harmonics checkpoint still require separate work. Keep the project ledger open for the final pair. Neither Arc02 feature tip was pushed. No release branch, version, tag or publication changed.
