# Reproducing the paired review

29 December 2026 · Sophie, coordinating · [Assignment](assignment.md) · [Project ledger](../../ledger.md) · [Independent verification](../../cdc-verification.md)

## Which question each comparison answers

| Comparison | Purpose |
|---|---|
| Original fork at `20c9f2a` through the crate move | Find inherited operations and test whether their successors or removal records exist. |
| Original planning reference `f56c915` and 0.7.3 `2439924` | Reproduce the research demonstration at its old pin. Use 0.7.3 as the musical compatibility baseline because it includes the dyads added after planning. |
| discrete-maths 0.1.0 and mt-rs 0.8.0 | Verify the first released migration with subsequent Project02/09 work included. |
| discrete-maths 0.2.0 and mt-rs 0.9.0 | Check continuity through the newer mathematical and musical features. |

The [lineage output](lineage.log) records full commits and every changed Rust path. [Registry results](packages.log) give the six archive hashes. [Delivery results](delivery.log) tie those versions to resolved manifests, installed commands and individual GitHub jobs. CC staged source in private scratch. CDC built independently. I assembled the evidence and handled both Git indexes. [Correction 1](cc-prompt-iteration01.md) keeps the original handoff distinct from the added replay.

## Reproduction

Use a new empty temporary directory. Set D and M to full clones of the two source repositories and P and Q to their respective planning worktrees. Copy this directory’s Rust files into the temporary directory. The tools use Rust 1.95 stable and 1.91.0 with rustfmt, Clippy, the host SDK, cargo-llvm-cov, Git, Make, tar, curl, jq, shasum and authenticated gh. Warm the Cargo registry cache for the versions below before the offline reader and standalone runs. Workflow logs record the compiler at review time. Use the same stable version for exact count comparisons.

```console
git clone --no-hardlinks -b 0.1.0 "$D" dm01
git clone --no-hardlinks -b 0.2.0 "$D" dm02
git clone --no-hardlinks -b 0.8.0 "$M" mt08
git clone --no-hardlinks -b 0.9.0 "$M" mt09
rustc --edition 2024 lineage.rs
./lineage "$P/project01-extract-general-maths/arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/artifacts/files.md" "$P/project02-remaining-maths/arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/population.md"
rustc --edition 2024 packages.rs
./packages
rustc --edition 2024 matrix.rs
./matrix
CARGO_TARGET_DIR="$PWD/cov08" make -C mt08 coverage-check
CARGO_TARGET_DIR="$PWD/cov09" make -C mt09 coverage-check
cargo install music-comp-mt-cli --version '=0.8.0' --locked --root "$PWD/install08"
cargo install music-comp-mt-cli --version '=0.9.0' --locked --root "$PWD/install09"
rustc --edition 2024 delivery.rs
./delivery
rustc --edition 2024 readers.rs
./readers
rustc --edition 2024 links.rs
./links
rustc --edition 2024 orbits.rs
./orbits "$P/artifacts/03-mathematics-in-mt-rs.md"
```

### P07–09 · What moved

[The original dispositions](../../arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/artifacts/files.md) and [successor population](../../../project02-remaining-maths/arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/population.md) match Git. The inherited 65 consist of 40 source files, 18 test files and seven examples. The first count in my probe missed two retired integration tests. Checking actual deletion diffs corrected the assertion. Commit `352a2b9` removed 13 MIDI sources, seven examples and those two tests. Commit `c89d49a` retired six WASM sources. All 37 remaining rows have named successors on both release tags. This is continuity of ownership. Tests may have been rewritten.

| Rust tree | Disposition of changes |
|---|---|
| 153 → 155 → 161 → 161 | The dyad baseline added two paths. Migration added six regression paths. The fixes pass changed only the CLI Rust entry in this last comparison. |
| 161 → 167 | Four OTH sources and two tests cover dyad spaces, held dyads, sequences and reading frames. The other 26 edits cover compatibility, geometry, orbits, constrained choice, identification, graph consumers and their tests. [The follow-on review](../../../project02-remaining-maths/arc06-constrained-choice-and-inventory/slice01-constrained-choice/artifacts/operations.md) owns these changes. All Rust blobs at `09f777b3` match 0.8.0. |
| 167 → 195 | The 28 additions cover the harmonics CLI and its test, nine examples, three acoustics modules, four OTH action/connection/return/voicing modules, registered scalar motion and nine library tests. The 27 changed files integrate those features, update terminology and adapt existing callers. Projects10 and 11 own musical choices. |
| Provider 20 → 42 | Nine new source paths cover groups, fibres, cycles, transport, integer lifts, search, traversal, ratios and logarithmic coordinates. Two example files and eleven tests exercise them. Three existing files changed. Projects03–05 own these extensions. |

The 34 and 45 Rust paths containing the provider name count explicit references, including tests. They cannot measure distinct operations. See the [independent accounting](../../cdc-verification.md) and the per-symbol records in the arc closes. Later work reuses and extends those laws.

I checked the ancestry through `e47c778` and `d906a88`, the running sum with Git history search, the inversion and pitch history with blame and the provider notices against the original licence. Reece McMillin’s chord differences, Ozan Kaşıkçı’s error handling and signed arithmetic, Tim van Cann’s scale prefix, Henry Sloan’s note and interval work and Duncan McGreggor’s corrected arithmetic have distinct provenance. The transferred generalisations preserve these origins. Both shipped NOTICE files retain the complete 2020 MIT permission. The provider also ships its own MIT licence. [Package comparison](packages.rs) checks original manifests, README, licences, Rust files, checksums, registry status, source revisions and lock references. A Cargo-installed executable alone cannot establish source distribution contents.

### P10–14 · Execution

The [standalone client](rhythm.rs) uses only the unpacked provider. It reconstructs pulses 0, 2, 7, 9 from gaps 2, 5, 2, 3 and checks signed carry, duplicate rejection and incorrect total rejection. Both versions pass on both compilers. The workspace CLI uses the adjacent library and one registry provider. The independently installed CLIs use registry packages throughout. Both identify D3 A3 G4 C5 as C⟨5⟩/D. The newer CLI also reports the seventh partial of A2 at 770 Hz, 31.17 cents below G5.

| Local native tests, each compiler | Provider | Workspace, all features | Library default | MIDI | Serde | Both |
|---|---:|---:|---:|---:|---:|---:|
| 0.1.0 / 0.8.0 | 71 | 1,131 | 1,035 | 1,041 | 1,057 | 1,063 |
| 0.2.0 / 0.9.0 | 157 | 1,183 | 1,080 | 1,086 | 1,103 | 1,109 |

These executions overlap. [First pass](matrix.log) retains a nonzero exit. Four invocations lacked the 1.91.0 components in the default Rustup home. I repeated the following in **each** provider clone with an isolated Rustup home containing rustc f8297e351, rustfmt 1.8.0 and Clippy 0.1.91. All four returned zero with no source changes.

```console
cargo +1.91.0 fmt --all -- --check
cargo +1.91.0 clippy --locked --all-targets --all-features -- -D warnings
```

The remaining tests, docs, lint and package checks passed on their first run. On Apple Silicon the fresh coverage gate passed with 8,325 of 8,574 lines in 0.8.0 (97.10%) and 9,904 of 10,209 in 0.9.0 (97.01%). All eight push runs in the delivery record passed at the tag commits. The earlier adopter workflow included Windows and Intel macOS. The newer workflow ran Linux only by prior decision. This comparison concerns pushes and makes no general claim about scheduled jobs.

[Reader tests](readers.log) used external registry clients, enabling MIDI and Serde together for mt and supplying serde_json. Rustdoc executed 18 and 14 provider checks, plus 67 and 60 adopter checks per compiler. The 67 include two compile-fail examples. The field manual comes from the corresponding source tag. It is separate from the packaged README. [Local link check](links.rs) found all 256 and 309 mt inline paths including 67 line references in each version, and all six newer provider paths. The original provider page had no such links. This checks file and line existence. It excludes external URLs, reference-style links and heading semantics. See the [release record](../../backlog.md) for public-link work.

### Original research control

The historical wrapper invokes Python. Current Rust-only instructions supersede that invocation. I kept the wrapper untouched and repeated its operations directly, with the same immutable early reference. Run the following from scratch, setting W to the absolute scratch directory.

```console
mkdir legacy baseline
git -C mt08 archive f56c915b2afe715f7f21c0fb4fca24e4669d2d60 -o "$W/legacy.tar"
tar -xf legacy.tar -C legacy
export CARGO_TARGET_DIR="$W/baseline"
cargo build --locked --manifest-path legacy/Cargo.toml -p music-comp-mt
cargo test --locked --manifest-path legacy/Cargo.toml -p music-comp-mt --test tests oth::
rustc --edition 2021 -L dependency="$W/baseline/debug/deps" --extern music_comp_mt="$W/baseline/debug/libmusic_comp_mt.rlib" "$P/artifacts/check-harmony.rs" -o baseline/harmony
rustc --edition 2021 -L dependency="$W/baseline/debug/deps" --extern music_comp_mt="$W/baseline/debug/libmusic_comp_mt.rlib" "$P/artifacts/four-returns/transport.rs" -o baseline/transport
rustc --edition 2024 "$Q/project08-discrete-maths-migration/artifacts/acceptance/cc-four-returns.rs" -o baseline/render
cd baseline
./harmony
./transport > walk.txt
cmp walk.txt "$P/artifacts/four-returns/walk.txt"
./render walk.txt Four-returns.mid
cmp Four-returns.mid "$P/artifacts/four-returns/Four-returns.mid"
cp -R "$P/artifacts/four-returns/check" check
cargo run --locked --manifest-path check/Cargo.toml
```

Eight targeted OTH tests passed. [Independent Rust orbit calculation](orbits.rs) built the graph by moving individual bits a semitone and verified all 14 orbit rows, 228 vertices and 1,200 directed adjacencies. The original strict reader found 13 matching attacks in each of four voices. The 49 musical rows and 698-byte MIDI matched the archived originals. [The three later replays](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/artifacts/acceptance/cc-correction-01.md) provide the separate candidate comparison.

#### Source target follow-up

A second check compared the text at each numbered source link. The 0.8.0 targets were sound, including a deliberate shift to the Orbit declaration. Fourteen links shifted in 0.9.0. [MT-08](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/artifacts/acceptance/README.md#guide-targets) closed when mt-rs restored the targets on release/0.9.x in [0b50f666](https://github.com/music-comp/mt-rs/commit/0b50f66674f48339b1c13230216ac80bb2d8be00). All 67 targets matched on recheck.

## Second execution of the independent maths tests

I also compiled Sol’s Rust oracle directly against the two libraries built by the standalone rhythm clients, using each dependency file to verify its source version. The [outputs](independent-maths.txt) matched byte for byte. The oracle covers 1,024 five-vertex graphs including disconnected pairs, 1,022 subsets across small periods, 15,625 assignment pairs and 65,610 layered cases. To repeat, set RLIB to each corresponding library file under rhythm-target-stable/debug/deps in turn, and ORACLE to the independent maths source identified in the review.

```console
rustc --edition 2024 -D warnings -L dependency=rhythm-target-stable/debug/deps --extern dm="$RLIB" "$ORACLE" -o check-maths
./check-maths
```
