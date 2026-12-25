# Arc01 local verification · 25 December 2026

[Reproduction](README.md) · [Independent review](../cdc-verification.md)

The coordinator tested immutable Git archives of the pair, then verified that each local release branch contained exactly the same commit. Sol independently reviewed the candidate and reconstructed the outcomes. Luna's proposal and the delayed intake correction are retained in the paired Project09 slice under artifacts/implementation.md.

| Repository | Baseline | Local release candidate |
|---|---|---|
| discrete-maths | 2f32bf25ec4bca03190626ffd6351d9b56ad703f | a46a747a0a2c6034a7114f6289bcb81bff37591f |
| mt-rs | e0481968d9b093d381e169a0305c89e002a05259 | 885b0715ac20e323bef38575f7308e9ab3d0d433 |

## Native checks

Apple silicon, Bash, locked Cargo workspaces, separate homes, targets and copied registry indexes and caches. Rust 1.91.0 used the existing isolated toolchain with Clippy and rustfmt. Stable was Rust 1.95.0. Both passed the checks below. Totals are per configuration and include applicable doctests. The configurations overlap.

| Configuration | 1.91.0 | Stable |
|---|---:|---:|
| Provider all features | 53 | 53 |
| Provider release integration tests | 36 | 36 |
| mt workspace all features | 1,117 | 1,117 |
| mt library default | 1,021 | 1,021 |
| mt library no defaults | 1,021 | 1,021 |
| mt library MIDI | 1,027 | 1,027 |
| mt library serde | 1,043 | 1,043 |
| mt library MIDI and serde | 1,049 | 1,049 |

Both compilers passed formatting, denied-warning lint and rustdoc, including the six mt lint configurations. Each ran both changed README examples and the library guide example, and checked 67 line links including 41 named targets. No manifest or lockfile changes. Cargo metadata, normal tree and all four provider references in three tracked files agree.

Stable provider line coverage reached 844/887 (95.15%). Eight LLVM profile hash diagnostics named petgraph, hashbrown and foldhash functions. The integrated mt-rs coverage gate passed at 8,694/9,024 (96.34%) including **86/86 executable lines** in dyad_space.rs. The five integrated diagnostics named memchr count_raw. Neither dump identified a function in either library.

A complete second make coverage-check used the actual local provider, a clean export of the same mt-rs commit, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0 and RUST_TEST_THREADS=2 in a private build. It reported 8,694/9,025 (96.33%) with no hash diagnostics. Both builds exceed the native 90% gate. Single-thread LLVM JSON exports show 234 covered graph lines in both, with 257 versus 258 measured. Only the second export includes the unexecuted i < j filter region at graph.rs line 169, columns 37–42. This matches the [earlier measurement finding](../../../../project01-extract-general-maths/backlog.md#dm-03--verify-coverage-accounting). No test was skipped to obtain the second measurement.

The normal replay exited zero on both compilers. The coordinator compared all 20 provider and 198 adopter tracked files on both integrated branches byte for byte with each tested source export.

## Output comparisons

All three research transcripts matched byte for byte with candidate dependencies. Each original and migrated order comparison produced 1,824 stack readings, 696 dyad readings and 18,216 rejections. All 20,736 rows and the 81 output lines of the four CLI examples were identical. SHA-256 digests are for complete output, including final newlines.

| Transcript | SHA-256 |
|---|---|
| orders.out | df6ec3d38cadf7b1706478d4600b1e9fc334d8093afaf6234da4ae5a6c9ad6cd |
| cli.out | d4927c0736b29485bec9a627d5588f43fce4b1e43b5faf1289bd85d017742894 |

Sol's independent clients also ran against both locked builds. They checked 52,725 endpoint queries on 1,100 finite graphs, 65,536 input byte pairs, 900 graph queries, and the 228/48/39 split of disjoint pairs. All 630 ordered disjoint class queries recovered 4,260 ranked lineages. The original and new directed transcripts agreed on 72 dyad forms, 3,648 ordered disjoint pairs and 26,256 lineages.

## Package boundary

Both toolchains packaged and verified the standalone provider. Each staged build inspected all three package archives and dependency checksums, compared source and extracted CLI output, then ran an additional client using the extracted paths for both libraries. It found seven connectors and just one connection with two pure parents, D–A. Cross-compiler comparisons found identical file populations of 19, 170 and 9 members respectively. Uncompressed members differed only in the generated Cargo.lock of mt and the CLI.

| Staged archive | SHA-256 on 1.91.0 | SHA-256 on stable |
|---|---|---|
| discrete-maths | 01572201b537254bdaf651e2e0d5fec2ce0dd556177d7ad9e976e4c7ed739f5e | 1b90f09fbbaabe94099004c879fe41893e13465b8adbeac652443e4b937cdae4 |
| mt | 95073655116122779fd5d884500a45393891682a320409306d055a387c65b242 | 9001aadd4cc56edfe4067424d3dadefb071dcbcb69a18543a4de003e22d79926 |
| mt-cli | 71e9df1e048751aa3a38c38dc31479358568714e9d2c743b56f2bc23ec9df740 | 2b5ec2c324acaf84ce422d67b2c9769a5f9793e0f127356843cca6c43bce595b |

**Open release prerequisite.** A separate clean mt archive with a fresh unpatched Cargo home ran make package-check on stable. Cargo refreshed the crates.io index and found no matching music-comp-discrete-maths package (Cargo 101, make 2). Retest after the provider is published and release lock resolution is approved. No publication, version change or hosted release-branch run is part of this local gate.
