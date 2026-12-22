# CDC independent verification · Slice 01

**Verdict — accepted 2026-12-21.** Reviewer CDC `/root/cdc`, selected OpenAI Codex GPT-6.1 Sol High, independent of implementer CC `/root/cc` GPT-6 Luna High. Reviewed initial assignment at planning `b599f0685bb78fbd23ab11b312c8fc73bf7ed12a`. No refinement pass or implementation repair by CDC. Provider `cf645966426b5dd5fd81d038263c5b50729db2e5`, `release/0.1.x`, clean before/after; base `9953e60e3bb129e6431753d3e30333b573b16067`. Adopter `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`, clean and unchanged. All seven changed files read completely; licence and ignore preservation checked. Source, API, docs, tests and package reviewed under the approved contract, Rust guidance and code-review method.

## Reproduction

CDC scratch root `/private/tmp/cdc-discrete-s01-37dsj8z4`, distinct from CC's `/private/tmp/discrete-maths-cc-s01-5vCbe88M`. Selected local stable rustc 1.95.0 (59807616e), Cargo 1.95.0; exact rustc 1.91.0 (f8297e351), Cargo 1.91.0. `CARGO_NET_OFFLINE=true`, CDC target `target` under scratch. No global configuration or source repair.

All ten required commands exited 0: `cargo generate-lockfile` on an exact Git archive with regenerated lock byte-equal to committed lock; source-native `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings`, `cargo test --locked --all-features`, `cargo test --locked --release --test cyclic`, `cargo test --locked --doc`, `cargo +1.91.0 test --locked --all-features`, warnings-denied `cargo doc --locked --no-deps`, `cargo package --locked --list`, and clean `cargo package --locked`. Logs `gate-01.log` through `gate-10.log` and `results.json` identify exact cwd/commands/exits. Five integration tests and three doctests pass on stable and exact MSRV; five release integration tests pass.

The fresh archive SHA256 is `90d136ccb6b67c0cfae741587568df6398d369d583bab669199b6223556a4a59`, matching CC's separate observation. Ten archive members include both notices, tests and sources. Extracted README, LICENSE, NOTICE, lock and all Rust files are byte-equal to candidate; `Cargo.toml.orig` equals source manifest. Normalized manifest names the expected import, edition and compiler floor, with no dependencies. A separate external binary at `client/` resolves only `extracted/music-comp-discrete-maths-0.1.0/Cargo.toml`, demonstrated by `cargo metadata --locked --format-version 1`; normal dependency tree has only the provider beneath the binary. Generate-lockfile, run, metadata and tree all exit 0. The external client asserts the literal 16-pulse example, internal wrap reconstruction, equal-endpoint full turn, invalid second endpoint and maximum-period seam. No in-tree substitute.

## Row walk

| Row | Disposition and evidence strength | Independent observation |
|---|---|---|
| S01 | done, reproduced | Exact seven allowed files against base; unchanged LICENSE/.gitignore; clean provider and untouched adopter pin. |
| S02 | done, reconciled | Manifest/exports plus extracted-client metadata confirm name/import, edition 2024, MSRV 1.91.0, zero dependencies. |
| S03 | done, reproduced | `positive_ordered_gaps` literal/equality/wrap/period-one and ordered-stack error pass; shared subtraction implementation reviewed. |
| S04 | done, reproduced | Period 12/16, singleton and [3,8] nonzero cut produce required complete gaps. |
| S05 | done, reproduced | Literal rotated rhythm and all rotated finite cuts preserve orientation/start and omit repeated endpoint. |
| S06 | done, reproduced | All error variants, competing-failure order, external wildcard match and borrowed-input reuse tested; full implementation order reviewed. |
| S07 | done, reproduced | Debug/release maximum-word and invalid totals pass; checked remaining budget, positive subtraction and u64 modular addition safe. No input mutation/partial returned result; linear fixed-array work. |
| S08 | done, reproduced | Test enumerates 127 nonempty seven-pulse subsets and exactly 448 cuts. Oracle literally walks one pulse; each gap is independently checked before inverse rotations. |
| S09 | done, reproduced | README retains title and both interpretations; three public doctests and warning-free docs pass; errors/fields documented. README hidden-result presentation follow-up is nonblocking and assigned to Slice 03. |
| S10 | done, reconciled | Distributed original MIT text matches historical/current adopter; provider licence unchanged. Reece's formula verified at full `4eb377a529dcefdf7382c2c2480a9fc8fcb87b51`, Ozan error-handling at `fbabefaab6edc8b428d5e74f8dbb5d7e4edc4245`; current Duncan OTH witnesses checked. Earlier fiber origin `f7237914f73f6376fa095714977088868d3e1d84` is additionally identified by CDC. No omitted contributor found. |
| S11 | done, reproduced | Entire required clean gate set above passes, including exact 1.91.0 and verified package. Regenerated lock compared from isolated copy to avoid reviewer source mutation. |
| S12 | done, reconciled | Fresh external binary runs against extracted archive; exact manifest, dependency tree, contents and checksum checked. |
| S13 | done, reproduced | CC report intake covers current authority/source/error semantics, all 13 rows and failed read recovery. Every row reconciled; real accepted identity and next owner are explicit. |

## Scope and bubble-up check

13 opening rows, 13 CC attestations and 13 CDC dispositions; no open/deferred/no-op row. No source mutation by CDC, artifact placement mismatch, silent omission or acceptance softening found. Temporary build/log/client directories remain scratch evidence; no new durable supporting artifact needed. CC's failed reference-path read and recovered guidance truncation remain disclosed. No failed source gate observed.

Slice 01 delivered the arc's provider increment and leaves source adoption to Slice 02. The arc breakdown and original capability remain correct; only status and accepted identity need amendment. The next slice may now consume exactly this provider. Arc composition, remote CI, registry availability, integration/publication and later-arc execution remain unproved/unauthorised as applicable. Retrospective is linked separately; it supplies no correctness gate.
