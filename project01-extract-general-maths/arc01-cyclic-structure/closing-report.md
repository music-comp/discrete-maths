# Arc 01 · Cyclic structure — accepted close

**Accepted and closed 2026-12-22.** CDC `/root/cdc` assembled the close; independent manager `/root` accepted the corrected assembly `66b23b4880e51a8da0895388348980ebb83b30c5` and the exact source pair below after reviewing all four closes/reviews, fifty slice rows, implementations/provenance, residual owners and retrospectives. A01–A10 are done. The original verdict covers local source and staged integration. The [hosted follow-up](#hosted-ci-and-formal-closeout) completes the requested GitHub check. Authorised execution stops at Arc 01.

## Capability and exact pair

Positive ordered gaps, canonical circular gaps, full-turn reconstruction and raw exclusive starts now belong to one independent Rust library and serve the real chord, Scale and OTH callers. Ordered stacks, canonical sets and raw recipes retain distinct contracts; public musical APIs/errors/wire remain intact.

| Destination | Accepted source |
|---|---|
| Provider | `03df7dc76fb8ae556ae3cf762ad037a73bc01314`, `release/0.1.x`; music-comp-discrete-maths 0.1.0, edition 2024, MSRV 1.91.0, zero dependencies. |
| Adopter | `f2e07bba0cd460184f3bd1da4ebb594b2edda131`, `project01/discrete-maths-arc01`; mt/CLI 0.7.2, original edition 2021/MSRV 1.91.0, development lock. |

Both reserved worktrees are clean/read-only. Original pins and approved package/Rust choices remain in the [project plan](../project-plan.md#scope-and-authority). Duncan authorised Arc 01 only; all six provider arcs target release/0.1.x, but no next arc or push/merge/tag/publication is authorised. Protected owner main/dyad work was not used for implementation.

CDC GPT-6.1 Sol High independently reviewed CC `/root/cc` GPT-6 Luna High, without substitutions. CDC owns planning/assembly; the manager neither implemented source nor assembled this close and supplied the final independent arc verdict below.

## Four-slice walk

| Slice | Accepted rows and records | Handoff |
|---|---|---|
| 01 | 13: [close](slice01-cyclic-gaps/closing-report.md), [review](slice01-cyclic-gaps/cdc-verification.md), [retrospective](slice01-cyclic-gaps/cdc-retrospective.md) | cf645966 provider |
| 02 | 12: [close](slice02-chords-and-modes/closing-report.md), [review](slice02-chords-and-modes/cdc-verification.md), [retrospective](slice02-chords-and-modes/cdc-retrospective.md) | cf645966 + dbd4879 |
| 03 | 11: [close](slice03-prefixes-and-rotation/closing-report.md), [review](slice03-prefixes-and-rotation/cdc-verification.md), [retrospective](slice03-prefixes-and-rotation/cdc-retrospective.md) | 03df7dc + dbd4879 |
| 04 | 14: [close](slice04-scale-and-composition/closing-report.md), [review](slice04-scale-and-composition/cdc-verification.md), [retrospective](slice04-scale-and-composition/cdc-retrospective.md) | 03df7dc + f2e07bb |

Four promised slices delivered; all fifty slice rows reproduced. Source commits: provider cf645966/03df7dc; adopter 717b519/21b2225/dbd4879/f2e07bb. One numbered documentation refinement, all self-corrections and all five immutable issued prompts are preserved. No capability was silently dropped.

## Operation and coverage reconciliation

Detailed origin/history/use-site evidence is in the Slice 02/04 closes above and the packaged NOTICE.

| Stable key | Destination and former production computation | Retained policy/provenance |
|---|---|---|
| CY-GAP | cyclic::forward_gap; ordered Chord::from_string pairs | Equality is a full turn. Parsing/root/patterns remain musical. Reece McMillin origin, Ozan error handling and Duncan maintenance traced. |
| CY-STEPS | cyclic::cyclic_gaps and checked inverse points_from_gaps; ChordScale::new and pc_chord_step_sequence share one private adapter | Canonical four-PC invariant/strict wire retained; Duncan's original and validation history traced. The inverse also implements the closed-cycle specialization below. |
| SQ-PREFIX | sequence::exclusive_prefix_sums for raw Scale::absolute_intervals; existing fixed-array inverse for validated OthMode::new | Tim van Cann's inherited Scale body traced. Ascending stored-recipe meaning on descending scales, complete Interval values and OTH rotation/wire identity retained. |
| SQ-ROTATE | Standard slice rotate_left replaces private rotate_steps loop | Existing Scale rotations remain standard; musical deduplication stays local. Duncan's indexed-loop origin traced. |

Three extracted operation families, four provider APIs and five former arithmetic sites, plus one standard rotation substitution at a sixth site. The inverse is not counted twice because OTH uses it as the closed-cycle implementation of exclusive starts. Two inherited lineages moved. Both MIT notices and all identified original contributors travel with checked packages. No unresolved Arc 01 operation remains.

Remaining coordinate/signed traversal work belongs to Arc 02; finite sets/orbits/parent matching to Arc 03; stacks/duality/physical voicings to Arc 04; graph/distance/centrality to Arc 05; assignment/paths and residual CLI/examples to Arc 06. These are original roadmap owners, not new omissions. quartal/modes already delegates to the shared mode implementation; re-exports add no duplicate prefix. Error definitions, vocabulary and validated musical constructors remain local.

Full tree queries rederive 65 historical Rust files (40 src/7 examples/18 tests) and unchanged pinned/final 153 (70 library source/3 CLI source/7 examples/72 library tests/1 CLI test). These are denominators, not completed project-wide algorithm dispositions. P07/P08 remain open across later arcs.

## Joint proof and reproducibility

The [final source development route](/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/discrete-maths-arc01/docs/discrete-maths-development.md) confines Cargo home/target to a subshell. The [CC-authored stage helper](slice04-scale-and-composition/artifacts/stage-packages.sh), inspected and independently executed, can be rerun from the canonical project directory:

```sh
bash arc01-cyclic-structure/slice04-scale-and-composition/artifacts/stage-packages.sh \
  /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x \
  03df7dc76fb8ae556ae3cf762ad037a73bc01314 \
  /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/discrete-maths-arc01 \
  f2e07bba0cd460184f3bd1da4ebb594b2edda131
```

It prints an owned evidence directory, uses normal read-only index access and never publishes. Only two staging manifest deltas are permitted; source lock remains byte-identical. All three archives' normalized metadata, licences/notices/source/test/example/data bytes and extracted paths were checked. Both extracted libraries resolve in client/CLI metadata, preventing published mt 0.7.2 shadowing. All three downstream checksum edges agree. The helper's final subshell compares all four extracted/source CLI outputs internally. CDC independently confirmed those cmp trace entries and also performed additional, separately credited source/extracted comparisons; her initial missed-block criticism is corrected in the Slice 04 review and retrospectives.

| Staged archive | SHA256 |
|---|---|
| Provider | e0830c33371b839bb6e6c97344e742c2d719504ad886596969c76d99926483cf |
| mt | 5f76a4973037a7d6d30b18d815dd91d003909d083323ad54d0fb416d20d39f77 |
| CLI | 515c27de7a5c22ce3eb8dd30a854802ffaa4e8fb119f39f8e39e861304f38c81 |

CC, CDC and manager executions are distinct. CDC final scratch `/private/tmp/cdc-discrete-s04-shrjozj3` and fresh stage `/private/tmp/discrete-maths-stage.nAZbh1ZI` independently pass the full stable 1.95.0/exact 1.91.0 compiler/feature matrix, native lint/docs, 7540/7815 line coverage (96.48%, floor 90%), provider gates, unchanged musical replay and outside client/CLI proof. Exact commands, populations, retention decisions and failed retries are in child reviews; they are not duplicated here. The manager's fresh arc-scale execution follows below.

**Release boundary:** clean unpatched native make package-check with normal index access still fails (make 2/Cargo 101), missing provider. Source/staged success does not establish registry availability, a release lock, integration/version/publication decisions or hosted CI. Offline, DNS, missing-registry, offline-stage no-hash and successful normal-stage observations remain separate. No hosted Linux/macOS Intel/Windows CI or remote mutation occurred.

<a id="provisional-arc-ledger-walk"></a>

## Arc-ledger walk

All ten rows are done under the manager's final verdict. Child-record, source/operation and residual reconciliations are distinguished from freshly reproduced composition evidence.

| Row | Disposition | Prepared evidence |
|---|---|---|
| A01 | done — reconciled | 13 accepted Slice 01 rows and independent archive/client. |
| A02 | done — reconciled | 12 accepted Slice 02 rows, actual adoption and preserved refinement. |
| A03 | done — reconciled | 11 accepted Slice 03 rows, raw prefixes, std rotation policy, README and CI-source limits. |
| A04 | done — reconciled | 14 accepted Slice 04 rows and exact final pair. |
| A05 | done — reproduced/reconciled | Same extracted dependency serves rhythm and real musical callers; former formulas removed. |
| A06 | done — reproduced/reconciled | Both inherited lineages preserve equality/wrap/descending recipe and credit. |
| A07 | done — reproduced/reconciled | 495 sets/11880 permutations, 56 requests/52 modes, fiber/wire/collision and D-bass compose. |
| A08 | done — reproduced/reconciled | Native/compiler/features, original replay, staged/extracted pair; unpatched/hosted limits explicit. |
| A09 | done — reconciled | Source populations, operation/residual owners and project bubble-up reconciled. |
| A10 | done — reconciled | Independent manager executions and explicit final verdict below, at the reviewed assembly and exact pair. |

## Independent manager reproduction

The following section is supplied by `/root`; CDC does not relabel it as her own run. The manager additionally reported its final ten-invocation stable/exact-1.91.0 matrix passed with RUSTFLAGS=-D warnings and --locked, plus fresh make lint/docs and 7540/7815 line coverage (96.48%). Its canonical helper run at `/private/tmp/discrete-maths-stage.farHhiRp` exited 0 and all three hashes matched its separately written stage. These completed executions are attributed to `/root`; its final decision is recorded next.

### Independent composition reproduction by the manager

The managing context `/root` did not implement either source change or assemble the CDC close. I tested fresh Git exports of `03df7dc76fb8ae556ae3cf762ad037a73bc01314` and `f2e07bba0cd460184f3bd1da4ebb594b2edda131` against mt-rs `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`. I used the local stable toolchain (1.95.0) on macOS arm64. My temporary evidence root was `/private/tmp/discrete-arc01.xXAbB7`. The runs below are independent of CC's and CDC's runs.

**Musical parity (A05–A07).** The original archived replay at the predecessor passed unchanged. On the candidate a disposable Cargo home patched only the versioned provider, with the resolved package ID, manifest and direct mt dependency checked in locked metadata. I compiled the two original Rust probes against that candidate library, ran the orbit checks, compared the full walk and rendered MIDI to the originals with `cmp`, and ran the strict reader. All 9,600 directed voicing checks, 49 musical rows and 52 attacks matched. MIDI SHA-256 was `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0`. The naming probe checked 2,016 generator/bass symbols and compared the dyad criterion on 5,472 orders. Five CLI outputs matched the predecessor byte for byte, including both D-bass readings, octave-free input, an altered stack and an open quintal chord.

The [public comparison probe](artifacts/parity.rs) preserves the independent full-output comparison that individual assertions cannot reconstruct. In particular it compares all ordered inputs with duplicate pitch classes as well as all 11,880 valid permutations. For each revision, from its mt root with a separate absolute target and the candidate patch only on the new build, run the same probe against the default-feature library. Set `probe` to the absolute path of the linked Rust file and `out` to a different empty scratch directory for each run.

```sh
export CARGO_TARGET_DIR="$out/target"
cargo build --locked -p music-comp-mt
rustc --edition 2021 -L "dependency=$CARGO_TARGET_DIR/debug/deps" \
  --extern "music_comp_mt=$CARGO_TARGET_DIR/debug/libmusic_comp_mt.rlib" \
  "$probe" -o "$out/probe"
"$out/probe" > "$out/transcript"
```

The two stdout transcripts compared equal with `cmp` (25,714 lines, SHA-256 `04a5b833b05554352c40ec57eb9a33598360c77fd40cac8adbdfbdecf835126b`). They include 1,728 chord triples and eight parser edge cases, 3,240 scale requests (552 accepted, 2,688 rejected), all 20,736 ordered PC arrays, the mode catalogue and the expected Q777/Q877 multiset collision. The diagnostics use Rust Debug output for comparison on one toolchain, not as a stable wire format. The first scratch probe failed to compile after moving a Result. Borrowing it fixed the harness before either measurement.

**General mathematics and packaging (A05, A06, A08).** Both local provider CI command sets passed, including Clippy and formatting with the exact minimum toolchain in a private Rustup copy. Separate external probes against packaged provider code on 1.91.0 checked all four-element arrays with entries 0 through period+1 for periods 1 through 9 (39,957 partition and 341,886 reconstruction attempts with starts 0 through period), plus 75 large endpoint pairs. The prefix oracle summed preceding slices in u64 for all 137,257 recipes of lengths zero through six over zero, one, two, the two middle u32 values and the two largest values. All checks passed.

For an independent stage I added the provider workspace member and the versioned path only in scratch. Native package verification with index access succeeded. I compared all three source directories to their extracted counterparts and checked the bundled licence and notice. The extracted mt lock named the staged provider checksum and the CLI lock named both staged checksums. Metadata and trees for a new rhythm and harmony client and a copy of the extracted CLI each resolved the two extracted libraries. The client exercised the period-16 rhythm and wrap, chord parsing, rejected unsorted input, equal endpoints, overflow, both scale directions, 56 rotations and 52 distinct modes across 14 orbits. Five extracted CLI outputs matched baseline. The unpatched adopter's `make package-check` against the normal index exited 2 (Cargo 101, missing provider). This remains a release gate. No hosted CI was run.

## Independent final verdict

Supplied by the managing context `/root` on 2026-12-22 and integrated by CDC:

> **ACCEPT Arc01** at planning assembly `66b23b4880e51a8da0895388348980ebb83b30c5` and source pair `03df7dc76fb8ae556ae3cf762ad037a73bc01314` + `f2e07bba0cd460184f3bd1da4ebb594b2edda131`. I reviewed all four slice closes/reviews, the fifty row dispositions, actual implementations and provenance, corrected assembly, residual owners and retrospectives. A01–A04 reconciled, A05–A08 independently reproduced at the final pair including ten runs, package and transcript checks, A09 reconciled, A10 satisfied by this attributed verdict. Accept as local source and staged integration only, with registry-dependent release lock/unpatched package/hosted CI pending as documented.

The final bookkeeping preserves the reviewed source/helper/issued prompts; it records this decision and does not extend acceptance into a publication or later arc.

## Project bubble-up and endpoint

The [arc change history](arc-plan.md#version-history) records authority/models/ownership, exact handoffs, the nested-Cargo correction, README follow-through, fixed OTH inverse choice and unique parity fixture. These refine implementation/evidence without changing the original four-slice capability, package/Rust choices, six-arc roadmap or authorised endpoint.

The arc's promised capability is delivered by all four accepted children and the demonstrated pair; no missing Arc 01 work was reassigned to claim completion. P01 is done with the closed arc and attributed verdict; P02–P16 remain open. This is not whole-project maximum extraction or acceptance. The [arc retrospective](cdc-retrospective.md) follows through all four child analyses and is separate from acceptance.

Artifact inventory: one slice-local CC stage helper and one arc-local manager parity specimen, each with its actual need/authorship; no supporting transcript archive or extra scripts retained. Original research is unchanged. The Arc 01 endpoint has been reached; execution stops: no Arc 02 start without fresh authority, all six provider arcs still on release/0.1.x, and project/release gates retained.

## Hosted CI and formal closeout

On 22 December 2026 Duncan authorised the two discrete-maths pushes and the hosted check. Sophie pushed the existing planning close `39d7ddafcee1948bae86d9ed2001f95835a7980d` and the accepted provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314` together, then verified both remote refs. The release branch triggered [GitHub Actions run 50997210438](https://github.com/music-comp/discrete-maths/actions/runs/50997210438). Planning has no workflow.

Sophie checked the push event, branch, full SHA, conclusion and individual steps. Both [stable](https://github.com/music-comp/discrete-maths/actions/runs/50997210438/job/157441457471) and [Rust 1.91.0](https://github.com/music-comp/discrete-maths/actions/runs/50997210438/job/157441457976) succeeded on Ubuntu. Formatting, warnings-denied Clippy, tests, release integration tests, warnings-denied docs, package listing and verified packaging all passed. The run completed at 07:09:33 UTC.

**Arc 01 is formally closed.** This dated result supplements the earlier independent verdict. It supersedes the provider CI status at that review. It does not establish hosted mt-rs results or resolve the registry gate. The adopter remains local at `f2e07bba0cd460184f3bd1da4ebb594b2edda131`. No merge, tag or publication occurred.
