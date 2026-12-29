# Arc04 independent composition review

29 December 2026 · Fresh composition reviewer (`pair04`) · OpenAI Codex, requested GPT-6.1 Sol High · aarch64-apple-darwin

## Judgement

**Pass for the reviewed local pair. No material finding or unresolved composition defect.** The exact arithmetic, explicit period reduction, existing fifth-stack demonstration and new complementary-stack/comma demonstration compose correctly. This is independent composition evidence for A1–A3 and S1–S5; the coordinator retains acceptance and ledger ownership. Project04 remains open. No registry or hosted-CI claim follows from this review.

The reviewer made no source, manifest, lockfile, version, configuration or Git mutation in either release checkout. Only this report was written in the planning repository. All generated programs, snapshots, archives, logs and targets are private under `/private/tmp/project04-pair04.ZgOYJh`.

## Pins and provenance

| Component | Independently checked value |
|---|---|
| Provider checkout | `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.2.x`, branch `release/0.2.x`, clean before and after |
| Provider commit | `39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b` |
| Provider tree | `28160b55101ee472dcef97c00a85d118a9209842` |
| Consumer checkout | `/Users/oubiwann/lab/music-comp/mt-rs`, branch `release/0.9.x`, clean before and after |
| Consumer commit | `ebcfa3d37d8c8bf7e148528771101d67af4806c1` |
| Consumer tree | `5516a2a0f1151efe7588bb4d28531382c5ec4c21` |
| Consumer baseline source | `13b9dbec:crates/mt/examples/pure_fifths.rs` |
| Compiler | `rustc 1.95.0 (59807616e 2026-04-14)`, LLVM 22.1.2 |
| Cargo | `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` |
| Fresh provider archive | `pinned-provider-target/package/music-comp-discrete-maths-0.2.0.crate` under private scratch |
| Archive SHA-256 | `45903683665bab2d6f9980df79b2c55404eac1d16a8df15f4e79f40d64b57cab` |
| Actual extraction | `/private/tmp/project04-pair04.ZgOYJh/music-comp-discrete-maths-0.2.0` |

The archive was newly built from the clean pinned provider with verification enabled. Its digest exactly reproduced the changed development guide; `.cargo_vcs_info.json` independently recorded the intended provider commit. An initial package from a Git archive was also built, but was not used for the final checks because it lacks Git packaging provenance. The final consumer snapshot was exported with `git archive` at the exact consumer pin.

`cargo tree --locked -i music-comp-discrete-maths` showed one extracted 0.2.0 provider, reached by `music-comp-mt` and then `music-comp-mt-cli`. A separate Rust assertion over full Cargo metadata confirmed exactly one provider package, the extracted manifest path, and null registry source. Overrides were confined to the command line and the private client manifest. No shared or personal Cargo configuration was changed.

## Independent inputs and expectations

The private edition-2024 Rust client used the actual public provider and consumer APIs. Its oracle widens complete numerator and denominator products to `u128`, computes their Euclidean GCD, reduces, and only then attempts `u64` conversion. It does not reproduce the provider's cross-cancellation algorithm. The expected value is a complete `Result<(u64,u64), RatioError>`, so false success, false overflow and unreduced results fail independently.

Inputs were all raw component combinations `n,d = 1..=17`, plus the Cartesian combinations of numerators `[1,2,3,7,11,M/3,M/2,M/2+1,M-4,M-2,M-1,M]` and denominators `[1,2,3,7,M/2+1,M-1,M]`, where `M = u64::MAX`. All 373 constructed values were paired. Each pair checked multiplication, left/right division and right/left division: **417,387 exact Result comparisons passed**.

Additional named witnesses checked nontrivial cancellation `(35/66)(22/49)=5/21`, separate true numerator and denominator overflow, forty successful ascending fifths yielding `12157665459056928801/1099511627776` and failure on the forty-first, `2 ÷ (3/2)=4/3`, `(3/2)(4/3)=2/1`, and both `81/80` and `80/81`. Explicit reduction retained the original D1 witnesses (6, 7 and 8), below-unity/non-octave `1/9` at period 3, both E reductions with two retained octaves, and the distinction between directed `80/81` and its octave reduction `(160/81,-1)`.

Independent musical expectations used `C3 = 440 × 2^(-21/12)` and, for each expected key `k`, `440 × 2^((k−69)/12)`. Frequencies were checked at relative tolerance `1e-12`, residuals at absolute `1e-8` cents. Expectations were stated independently of provider grid selection and consumer example internals.

| Witness | Independently reproduced result |
|---|---|
| Quintal stack | partials `[16,24,36,54]`; nearest MIDI `[48,55,62,69]`; `C⟨5⟩` |
| Quartal dual | partials `[54,72,96,128]`; nearest MIDI `[69,74,79,84]`; `A⟨4⟩` |
| Join and span | shared partial 54; `128/16 = 8/1`, exactly three octaves |
| Lower E route | partial 80, `5/4` after two-octave reduction, E5/MIDI 76, `654.063913251497 Hz`, `−13.686286135165 cents` |
| Upper E route | partial 81, `81/64` after two-octave reduction, E5/MIDI 76, `662.239712167140 Hz`, `+7.820003461550 cents` |
| Directed comma | `81/80`; residual difference `21.506289596715 cents`; reverse `80/81` |

The eight stack-voice physical frequencies, MIDI selections and signed residuals passed separately. OTH symbols were checked on the projected ordered pitch classes; this does not identify their physical frequencies with 12-EDO. The new executable's entire seven-line output matched an independently stated expected transcript. The entire five-line `pure_fifths` output matched the independently stated expected transcript **and the actual pre-change executable** byte for byte.

## Commands and results

Commands below use the exact scratch path. For compactness, `PATCH` in prose means the actual invocation argument `--config 'patch.crates-io.music-comp-discrete-maths.path="/private/tmp/project04-pair04.ZgOYJh/music-comp-discrete-maths-0.2.0"'`; it was not a shell variable or shared configuration. Cargo commands ran offline. Standard tools were invoked directly; all custom probes and harness preparation were Rust.

1. `git rev-parse HEAD HEAD^{tree}` and `git status --short --branch` in each release checkout: pins matched, both clean.
2. `git archive --format=tar --output=/private/tmp/project04-pair04.ZgOYJh/consumer.tar ebcfa3d37d8c8bf7e148528771101d67af4806c1`, followed by `tar -xf ... -C .../workspace`: exact consumer snapshot.
3. `cargo +1.95.0 package --locked --offline --manifest-path /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.2.x/Cargo.toml --target-dir /private/tmp/project04-pair04.ZgOYJh/pinned-provider-target`: **52 files packaged; verification build passed**.
4. `shasum -a 256 .../music-comp-discrete-maths-0.2.0.crate`, fresh `tar -xzf` and `cat .cargo_vcs_info.json`: documented digest and pin reproduced.
5. In private `workspace`, `cargo +1.95.0 tree --offline --locked PATCH -i music-comp-discrete-maths` and `cargo +1.95.0 metadata --offline --locked --format-version 1 PATCH`: single extracted provider. `CARGO_TARGET_DIR` was private for all consumer commands.
6. `cargo +1.95.0 build --offline --locked PATCH -p music-comp-mt --example pure_fifths --example two_routes_to_e --example periodic_harmonics`: **passed**. Actual resulting executables were run by the independent Rust client and retained parser harness.
7. `cargo +1.95.0 run --offline --manifest-path .../client/Cargo.toml`: **passed** all independent arithmetic, musical, stdout and metadata assertions. The private client directly depends on the extracted provider and private consumer library, with the same extracted provider patched for transitive resolution. Its new scratch lockfile was resolved offline; the consumer checks retained the pinned workspace lockfile.
8. `cargo +1.95.0 test --offline --locked PATCH -p music-comp-mt --example pure_fifths --example two_routes_to_e`: **2/2 tests passed**.
9. `cargo +1.95.0 test --offline --locked --manifest-path .../music-comp-discrete-maths-0.2.0/Cargo.toml --test ratios` and a separate `--doc` invocation, private target: **7/7 ratio tests and 43/43 doctests passed**.
10. Exported the pinned pre-change `pure_fifths.rs` as private `pair04_baseline.rs`, ran it with the same package override, and used `cmp baseline.stdout pure_fifths.stdout`: **equal, exit 0**.
11. Replayed the verbatim `periodic()` and `fifths()` assertions from Project10 Arc03 `artifacts/examples.rs` on the freshly generated outputs: **passed**. A Rust helper replaced only its orchestration/main to read current stdout files; it did not change parser predicates. This focused replay covered debug output; the original debug/release packaging harness remains coordinator evidence.
12. Copied the standing `project04-acoustics/artifacts/harmonics-review/main.rs` unchanged into private `client/src/bin/standing_study.rs`; `cargo +1.95.0 run --offline --locked --manifest-path .../client/Cargo.toml --bin standing_study`: **passed**, including both stacks, both E5s, the exact reference/overflow checks and **8,619 signed two-step compositions** on the current pair.

Review invocation corrections: `cargo tree` rejects `--target-dir`, so its rerun used `CARGO_TARGET_DIR`; Cargo rejects combining `--doc` with `--test`, so both successful checks ran separately. Neither failed command exercised project code. The adapted retained-parser harness emitted one unused-import warning for the historical `Command` import; project code and assertions passed.

## Source and documentation assessment

Read the complete provider candidate diff, `PositiveRatio` invariants and reduction implementation, both complete changed examples, the changed README passage and the complete development guide. Also read Arc04 plans/ledgers, the standing study, repository instructions, collaboration/Autonomous Mode guidance, Rust guidance and the change-review method. No further delegation was used.

The checked multiplication preserves lowest terms because its positive input components are already coprime, then both cross factors are removed. Internal reciprocal division preserves those invariants and cannot introduce a zero denominator. Reduction's prior algorithm now calls the exposed checked method without changing its policy. Both API rustdocs accurately distinguish exact arithmetic from period reduction and state the representability failure.

The consumer derives the fourth, registered stacks, E partials and directed comma using the public exact APIs. It performs octave reduction explicitly and rounds only during presentation. The fixed example's assertions and MIDI unwraps are bounded by its constant valid partials/options; they do not create a new public API failure contract. The README's quintal/quartal, tetrad and register explanations agree with the calculation. The guide's provider commit/tree/digest and invocation-scoped patch were verified; its release-check link exists. Publication remains separately authorised in the guide.

## Limits and evidence attribution

This reviewer independently ran Rust 1.95.0 on one native host and the focused checks above. The current [coordinator replay record](replay.md) supplies the wider Rust 1.91.0/stable debug/release, formatting, lint, docs, features, coverage, package/installed-CLI and twelve-root results. I inspected that record but did not independently rerun its entire matrix or establish hosted-CI status. Finite oracle checks are not an exhaustive proof over all `u64` ratios; source reasoning supports the same invariant beyond those cases. The fresh standing study likewise covers its stated finite 8,619 compositions.

No audio or listening claim was made: this is exact arithmetic, untimed harmony education, physical frequency and symbolic-projection verification. No publication, registry replacement, push, branch update, project closure or future arc was performed or inferred.

Private witness SHA-256 values: independent client source `fa5f4c8b3ba440f59fce3486ce19d9cae907be77e962aad7c32668f73e07fd64`; metadata `3f8ac8d7c9553597e72931d4669e0d99a21cf2740a5629b375c75a921d3c49da`; preserved fifths stdout `3bd0826d02a8b9444fd81b36b2e3c4bce50a0277b4dbcf81ff1c6bdcc528ad6f`; two-routes stdout `d40ae95c0cb926522e56956785d928190d72016562ccbb96225a186d31a25c19`. Scratch source/logs remain available for coordinator inspection; the independent input/oracle specification and observed outcomes are retained here.
