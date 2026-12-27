# D1 Arc01 independent composition verification

Author: Sol, fresh pair reviewer `sol_pair_gate`, OpenAI GPT-6.1 Sol High. Date: 27 December 2026. Implementer: Luna, OpenAI GPT-6 Luna High. This reviewer authored no production changes, changed no canonical planning records and performed no external actions.

**Verdict: PASS for A1–A4; no outstanding findings.** The independently reproduced D1 → M1 pair supports local close of provider Arc01. The coordinating CDC owns canonical acceptance. Project04 remains open, and this verdict authorises no D2, M2, integration or publication.

## Reviewed pair and child cutoffs

| Component | Base | Reviewed commit | Tree |
| --- | --- | --- | --- |
| D1, music-comp-discrete-maths 0.1.0 | `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` | `a5914c38efcb53fa9af9e041984ba71f25ebdd3f` | `0a430032d400bf6f4214227913150ffb62f4e36e` |
| M1, music-comp-mt / music-comp-mt-cli 0.8.0 | `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` | `e4bae9d9682772cbe9a1b92d96c12d298082ca54` | `7282a0150645c1eb927b762a6f20f2cbc398eb33` |

Reconciled the provider slice S1–S5 and its independent CDC verification at planning cutoff `66cb18b482a2804a9a6554550fc754ad47921112`, and the consumer slice S1–S5 and its independent CDC verification at `cddbc5fa65548b25d8760da961bf1b2c98cb9f41`. All ten child rows are done at those cutoffs. Read both arc plans and ledgers, both Rust-only repository instructions and the confirmed M1 assignment. Personally reviewed every changed source, test, README and workflow/development file in the exact pair.

## Independent execution

Fresh package replay directories were `/private/tmp/acoustic.QN7DPH7s/gate/d-stable`, `d-msrv`, `m-stable` and `m-msrv`. Both provider replays and both full consumer replays exited zero. Effective rustc and Cargo were asserted as 1.101.0 for stable and 1.91.0 for MSRV; the MSRV invocation explicitly selected `RUSTUP_TOOLCHAIN=1.91.0`.

| Check | Stable 1.101.0 | Rust 1.91.0 |
| --- | --- | --- |
| Provider fmt, locked all-target/all-feature warning-denied Clippy, warning-denied docs | pass | pass |
| Provider complete debug / release suites | 54 tests + 26 doctests per profile | 54 tests + 26 doctests per profile |
| Provider packaging, unpacked build, external README | pass; 19 examples | pass; 19 examples |
| Separate provider public oracle, debug and release | pass | pass |
| Consumer complete debug / release suites against stable D1 bytes | 1,078 tests + 59 doctests per profile | 1,078 tests + 59 doctests per profile |
| Consumer fmt, warning-denied Clippy/docs, staged library and CLI installation | pass | pass |
| Packaged consumer README and independent series client | 28 examples; client pass | 28 examples; client pass |
| Packaged public series clients, no defaults / midi / serde / both, debug and release | all pass | all pass |
| Eight real installed CLI comparisons against the identified release-base staged binary | byte-identical status/stdout/stderr | byte-identical status/stdout/stderr |

The retained [provider oracle](artifacts/d-probe.rs) independently enumerates exact rational powers rather than calling or reproducing the provider reduction loop. It covers all n,d=1…32 and periods a/b with 2≤a≤8 and 1≤b<a: 28,672 cases, including exact signed carry and expected overflow where the reduced result exceeds u64. It separately reconstructs 100,094 integer octave inputs, including 1…100,000, every u32 power-of-two neighbourhood and u32::MAX. Large-component exact ordering, cancellable operands, invalid components/periods, near-one overflow and terminal forward/reverse lazy iterator access also passed in all four compiler/profile combinations.

## A1–A4 disposition

| Row | Verdict | Independently established evidence |
| --- | --- | --- |
| A1 · Reviewed source | PASS | S1–S5 reconcile with the exact D1 tree and complete compiler/package replay. Five changed paths add the public ratio module, export, integration tests, README and the release-test selection. No manifest, lockfile, version or dependency changed. Private validated fractions, exact u128 ordering and checked cross-cancelled u64 products implement the intended bounded contract without a new dependency. |
| A2 · Exact arithmetic | PASS | The public power-search oracle checks canonical exact results and signed carry independently; the integer oracle verifies specialised/general agreement and reconstruction. Both profiles cover cancellation and explicit overflow. Inputs 3/4 at period 2 and 10 at period 3 retain carries −1 and +2. No floating approximation controls rational period selection. The 128-step limit is consistent with coprimality: a representable t-step intermediate implies the reduced period numerator to power t divides a product of two u64 endpoint components; the numerator is at least two, so t=128 cannot fit. |
| A3 · Real handoff | PASS | Both independent consumer toolchains used exactly the stable D1 extraction named below, not the separately packaged MSRV archive. Cargo metadata verified one resolved provider at that unpacked path in the source workspace and installed staged CLI; installed resolution also selected the unpacked mt-rs library. The separate musical client verified all ordered partials through 65,536, bit-exact direct Hz products, exact fractions, preserved register and typed failures. At 110 Hz it reproduces 770 Hz / 7/4 at index 7 and 1,760 Hz / 1/1 at index 16. |
| A4 · Continuity | PASS | Complete prior provider and consumer suites, rustdoc, packaged README clients, isolated feature clients, staged installation and prior CLI output comparisons passed on both actual compilers. The complete pinned diffs pass `git diff --check`; canonical source checkouts remained clean. Both slice-close records and coordinator close drafts reconcile with these independent results. Later checkpoint and release obligations remain explicit. |

The iterator stores a base and inclusive range, uses direct products, and validates the last product before yielding. Its constant auxiliary storage and terminal u32 behavior match the lazy provider contract. The consumer keeps its eager limit separate and delegates both numerical operations.

## Actual package identity

| Archive | Stable SHA-256 | 1.91.0 SHA-256 |
| --- | --- | --- |
| music-comp-discrete-maths-0.1.0.crate | `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea` | `9be042ed07201f1a3a2ae152c818df8ce6e713059fd8fe687793db51fe211e47` |
| music-comp-mt-0.8.0.crate | `3f8ce2c153f534d1f2121ebf87d093917103bae70f45f2421868f25c316f0975` | `14b27a5b97741745213ca4f37903fed4192ebbeb3e08bb5666ad41967e342782` |
| music-comp-mt-cli-0.8.0.crate | `8d63393248e35bc6dcf1ac388ca30fc01cdd2bf6981791e7c2bc81426cad1cfd` | `39f87b4016d5ec7e318ed2cdc93bd34ede2f6964730d557aeb2c730aef5ba46f` |

Both consumer invocations selected `/private/tmp/acoustic.QN7DPH7s/gate/d-stable/dist/music-comp-discrete-maths-0.1.0`, extracted from the stable archive with the recorded digest. The separately produced stable and MSRV unpacked trees were byte-identical for each of the three packages. Packaged source and README comparisons passed; all packaged provider and consumer library test bytes also matched their pinned source. VCS metadata names D1 and M1 with the expected workspace subpaths. There is no reverse dependency from the provider to mt-rs.

The published provider at the same version lacks the new operations. Scoped scratch Cargo overrides and disposable lockfiles make this a local staged rehearsal. Consumer packaging used `--allow-dirty --no-verify`, followed by actual compilation, installation and public-client execution of the unpacked packages. The existing offline registry cache was reused. This review establishes neither a newly isolated Cargo-home checkpoint, registry availability, hosted CI, coverage measurement nor merged release readiness. Coverage and the separate Project03 integration watch belong to coordinator evidence, not independently rerun claims here. DA01–02 have local evidence; DA07–09 retain their checkpoint obligations. All Project04 standing rows remain open as planned.

## Retention and replay

The durable fresh composition artifact is [artifacts/d-probe.rs](artifacts/d-probe.rs). Its independent consumer counterpart and feature driver are retained in the paired consumer arc as `artifacts/m-probe.rs` and `artifacts/feature-clients.rs`.

Use the [retained Rust replay guide](slice01-multiples-and-ratios/artifacts/README.md) with this arc's probe as the final provider argument. The actual invocations used `/private/tmp/acoustic.QN7DPH7s/verified OUT provider SOURCE PROBE`, with explicit stable or 1.91.0 environment selection and a fresh OUT directory. Repeat the resulting client with `cargo run --offline --release --locked` under the matching compiler for release arithmetic.

Raw transcripts `d-{stable,msrv}.log`, `d-{stable,msrv}-probe{,-release}.log`, `m-{stable,msrv}.log`, `m-{stable,msrv}-features.log`, `m-{stable,msrv}-cli.log` and `doc-recipe.log` are temporary evidence under `/private/tmp/acoustic.QN7DPH7s/gate`. The CLI comparison and documentation replay helpers are also temporary; they are not additional canonical deliverables. The separate consumer review records the musical feature and recipe execution in detail.
