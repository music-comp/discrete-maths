# Project01 · Arc06 · Assignment and optimal paths · slice01-optimisation-provider

[Plan](slice-plan.md) · [Assignment](cc-prompt.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Integration

Accepted locally on 24 December 2026 at `62ab685055a23771f5e443b04b2fdffa5b18e513`, from `8e6cd5266a6b7bc0298403eef1754bc609b44ad7`. Reverse application checked the final patch `039baaa08dc4e4b5bdc1d0f7b98a87061e34bac50741fe4fc1ee318706bf83d2`, including the Clippy correction and early exit for an empty first or second layer.

Moving (8, 0) to (1, 9) costs 16 in place and 2 after assignment. For a ≤ b and x ≤ y, |a − x| + |b − y| ≤ |a − y| + |b − x|. Uncrossing yields a sorted optimum. Original indices break ties and restore source order.

For a fixed last edge every prefix takes the same increment. K better prefixes at the same vertex therefore dominate a discarded one on every continuation. Within a tie, predecessor then prefix rank recursively orders indices from last to first. Every extension of a retained prefix still gets checked, even if it loses or a later layer is empty. Petgraph supplies weighted incoming stars and directed incidences. A single shortest-distance label or a Kth distance cannot reconstruct the ordered multiset of complete paths with this error contract. Bounded ranking, checked additions and reconstruction stay in the provider.

## Independent integration checks

I packaged an export of the commit with stable and 1.91.0. Formatting, locked warning-denying all-target Clippy, all features (36 tests plus 16 doc tests per compiler), six release suites, rustdoc with warnings denied, package listing and verification passed. SHA-256 values for my local archives were `c6f3910177b6ecd06a8ff2d60a9aadc8687cbdc8308e01e107899537bb4ad5ba` and `a72c744ee62438a4773e42cb37646c6c78b9dddd10ebae0471ad8ece93242fc5` respectively. Recursive comparison found identical files in the two extracted trees.

External clients executed README examples and earlier family controls including rhythm, 89,440 coordinate pairs, 4,096 masks, 5,914 permutations and 1,100 graphs. The [independent optimisation client](artifacts/opt.rs) checked 7,381 assignment pairs, 39,366 weighted ranked searches, maximum costs, losing overflow and 100 tied layers. To repeat, use the file as src/main.rs of a Rust 2024 binary with music-comp-discrete-maths as a path dependency pointing at the unpacked package and run cargo run --release. See [CDC's separate oracle](artifacts/oracle.rs) for overflow precedence.


## CC · Intake

### Arc06 provider · CC intake

Private exports at provider 8e6cd5266a6b7bc0298403eef1754bc609b44ad7 and music 24226d8cda266404ed5bc38cf1ba947bc31a769c. Issued assignment and plan/ledger at planning 45594772887a27d2e460240110b4f76442b3bb9d; paired arc plan/ledger at 09ba211. Shared worktrees and indexes are read only. Cargo home cargo links only the registry cache. Stable and isolated 1.91.0 toolchains are used.

Read the issued prompt, slice plan and ledger; both arc plans and ledgers; required project authority, attribution, proof and release sections. Read collaboration-framework and Rust guidelines, recovering the relevant prompt-authoring intake/correction sections and API-01/02/06, EH-01/02/04, AP-01/02/06. Read provider manifest, exports, README, NOTICE and CI, graph contracts and petgraph 0.8.3 edge iteration documentation. Read musical voice-leading assignment and fixed L1, quintal/fiber.rs positional L1, harmonize/viterbi.rs, harmonize/mod.rs validation and result construction, and affected tests and helpers. Source inspection includes git log --follow, blame and inherited-tree checks.

#### Contract readback

- voice_leading/mod.rs sorts signed sound and original index on both sides, pairs equal ranks and preserves note identity in source order. quintal/fiber.rs measures positional MIDI movement. The generic API uses i64 slices, unsigned absolute differences, checked u64 totals and typed length/overflow failures.
- voice_leading/min_l1.rs enumerates 24 permutations over ascending MIDI tuples. Uncrossing proves positional cost minimal for sorted tuples. Consumer types and spelling remain musical.
- harmonize/viterbi.rs retains K states per destination, stable sorting by cost with predecessor candidate/rank order. Final order is cost then reversed candidate indices. Check each retained extension before pruning, including losing extensions. A later empty layer cannot suppress earlier overflow. u64::MAX is valid.
- Per destination use a transient weighted petgraph incoming star and a bounded max heap of (total, predecessor index, predecessor rank). Retain backpointers and edge weights for ordered reconstruction. Initial layer has one zero-cost state per candidate. No unrestricted reservation for K. Missing edges and empty/unreachable layers remain distinct from cost overflow.
- harmonize/mod.rs owns raw-validation precedence, candidate generation, checked musical result construction and public errors; consumer adoption is a later slice. Provider exposes no petgraph types.
- Historical witnesses are Duncan McGreggor's 87956df voice-leading module, 4871c6b exact assignment, 7c89f63 harmonization sketch and 99414b6 checked result validation. Followed directory move cc84e27 and inspected original fork 20c9f2a. Preserve existing MIT notices and add source links for the new independent generalisation.

## CC · Implementation and proposed evidence

### Arc06 provider · CC proposed delivery

Private provider 8e6cd5266a6b7bc0298403eef1754bc609b44ad7; musical witness 24226d8cda266404ed5bc38cf1ba947bc31a769c. Proposed provider.patch SHA-256 039baaa08dc4e4b5bdc1d0f7b98a87061e34bac50741fe4fc1ee318706bf83d2. See intake.md for required inputs, source readback and ownership. No shared checkout, index, manifest, remote or version was changed.

#### Changes and design

- src/optimisation.rs and src/lib.rs expose checked positional L1, rank assignment, addition and ranked layered paths. Results own their data and expose read-only getters. Typed errors preserve mismatch lengths and destination overflow layer. Signed absolute differences include the full i64 range.
- Rank pairing sorts coordinates and original indices. The uncrossing inequality establishes minimum cost. Matching equal ranks preserves deterministic identities for duplicates.
- A transient weighted petgraph star per layer is cleared between destinations. Its incoming incidences drive prefix extension. Ascending callback order is documented, including the fact that a destination's complete star is built before checking its prefix sums. A bounded max heap selects (cost, predecessor index, predecessor rank), with backpointers and edge costs for reconstruction. This key preserves reverse-index tie order by induction on layers. Final ranking uses the same key with the final candidate and rank. No capacity is reserved from K.
- The first two empty widths are handled before allocation; later emptiness is encountered in sequence after earlier extensions. Every retained extension is checked before selection, including losing extensions. u64::MAX remains a valid cost.
- tests/optimisation.rs adds independent permutation and Cartesian oracles and boundary controls. README documents a nonmusical client. NOTICE.md credits the pinned musical witnesses, with existing notices retained. CI includes the new release test target.
- Changed files are .github/workflows/ci.yml, NOTICE.md, README.md, src/lib.rs, src/optimisation.rs and tests/optimisation.rs. The petgraph dependency and package manifest remain unchanged.

#### Evidence

Full output is check.log and commands are check.sh. Stable rustc 1.95.0 and rustc 1.91.0 each passed:

- cargo +TOOLCHAIN fmt --all -- --check
- cargo +TOOLCHAIN clippy --locked --all-targets --all-features -- -D warnings
- cargo +TOOLCHAIN test --locked --all-features, including 5 new integration tests and 16 doctests
- cargo +TOOLCHAIN test --locked --release --test cyclic --test sequence --test finite --test traversal --test graph --test optimisation
- RUSTDOCFLAGS="-D warnings" cargo +TOOLCHAIN doc --locked --no-deps --all-features
- cargo +TOOLCHAIN package --locked --list and cargo +TOOLCHAIN package --locked, including package verification
- cargo +TOOLCHAIN run --offline --manifest-path on an external nonmusical client using the extracted package as its dependency.

The focused assignment oracle checked 7,381 coordinate pairs across lengths 0 through 4 against all permutations. The path oracle checked all 6,561 ternary edge matrices on three two-candidate layers with K = 0, 1, 2, 8 and usize::MAX. Additional tests cover signed extremes, length mismatch, duplicate identities, callback order, missing edges, valid maximum costs, losing-prefix overflow, later emptiness, extreme empty widths, singleton width 100,000 with K = 2, maximum K and 50-layer ties.

An initial stable Clippy run returned 101 for collapsible_if. The nested condition was corrected, the patch regenerated, and the complete two-toolchain script subsequently exited 0. Fresh baseline git apply --check, git apply and exact directory comparison passed for the final patch. No provider defect was observed in these focused checks.

#### Proposed ledger dispositions

Independent review and the paired consumer remain pending.

| Ledger | Proposed evidence |
|---|---|
| Project01 slice S01 | Exhaustive signed permutation oracle, positional distinction and duplicate identity tests pass. |
| Project01 slice S02 | Checked addition, signed extremes, maximum finite cost and indexed overflow controls pass. |
| Project01 slice S03 | Exhaustive ordered Cartesian oracle, callback ordering, long ties, bounded histories and empty-layer precedence pass. |
| Project01 slice S04 | Petgraph incoming star, private backend, complexity bounds, source attribution and nonmusical documentation are in the patch. |
| Project01 slice S05 | Both toolchain gates, package verification and extracted nonmusical clients pass. |
| Project01 arc A01–A03 | Provider portion proposed complete with the preceding evidence. |
| Project01 arc A04–A06 | Consumer adaptation, full paired lineage and native/staged musical proof remain for the subsequent slice and independent review. |

Sophie owns integration and live Git. CDC owns independent reproduction and acceptance.
