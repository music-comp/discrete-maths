# Ordered traversals on a circle · Local acceptance

[Assignment](cc-prompt.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Sophie accepted S01–S05 after CDC's independent decision. Provider `e715c3c16e17875d72904c168fbb3c36b88381e6`, mt-rs `43427eb8720aacc491efc015d650556912f4954f`. Each assignment shared across two plans has a single delivery and one joint decision. The records below preserve CC's proposed status at handoff. Temporary file and log names in the contributor records refer to private scratch. The committed source and tests are the delivered change.

## Manager verification

Sophie repeated the provider's seven checks on stable 1.95.0 and exact 1.91.0 from the committed tree. Formatting, Clippy and docs with warnings denied, locked debug and release suites, package list and verified package all passed. Each toolchain built all README clients externally from its own extraction. The clock checks covered 89,440 ordered pairs and 30 extreme cases. SHA-256 of the standalone archives, in toolchain order, was `fa119f376fa8d94324ce2637bf12eebfffa3bd557385a2115a0ed7716f485af5` and `ddbef798a367a29358b8e7eea04041c58cbeeca83baaf7c549028cdcbfc5ac15`. Compare shipped input bytes rather than expecting different Cargo versions to emit identical archives.

The [traversal client](artifacts/traversal-client.rs) checks the entire permutation stream through order seven, then compares motions to a unit walk and cumulative sums to wider arithmetic. Both extractions produced the same result.

> PASS 5914 permutations, 10316 coordinate tuples in both directions, 420 signed walks, pulse and translation controls

To repeat, extract the verified package from target/package. Make a fresh edition-2024 binary with music-comp-discrete-maths as its sole path dependency pointing at that extraction. Copy the client into src/main.rs and run cargo run. Repeat under both toolchains. The Arc03 finite client also passed on both. A cyclic neighbour acts on each input position. Sorting a copy finds the gaps while keeping each gap attached to its original voice. A full singleton step returns to the same residue in the adjacent register.

### Reading the evidence against the ledger

CC grouped several checks under different row numbers in the proposed report. The issued criteria govern the decision.

| Criterion | Verified result |
|---|---|
| S01 | Inspected the fixed-array API, lack of dependencies, two licences and corrected NOTICE links. The 478a563 source predates the crates/mt move. |
| S02 | Recursively enumerated all permutations of orders zero through seven, ordered independently with a BTreeSet, and checked repeated exhaustion. |
| S03 | Compared 420 four-step walks to i128 sums including signed extremes, validating overflow and differences separately. Invalid starts fail even for zero steps. |
| S04 | Compared 10,316 tuples of lengths zero through four on periods one through eight in both directions. The nonempty distinct tuples sum to one signed period. The rhythm and nonuniform displacement controls discriminate the operations. |
| S05 | Verified both complete toolchain suites, the shipped source, README clients and consumer programs against each extraction. See the independent review for CDC's result. |


## Contributor evidence

### CC intake · Arc04 Slice01

Assigned GPT-6 Luna High. Read the issued prompt, slice plan and ledger,
both Arc04 plans and ledgers, planning AGENTS, project proof sections and
both Arc03 closing reports. Read collaboration-framework, rust-guidelines,
testing and work-verification guidance, manifests, CI, README, NOTICE,
provider modules/tests, mt CLAUDE and Makefile, and the specified mt
quintal, quartal and OTH sources. Recorded per-file follow logs, blame and
the 20c9f2a fork in history.txt, *.blame and fork.txt.

Verified clean provider b6241fabca5f9e50694f16feadda222c49e129ab and
adopter 43427eb8720aacc491efc015d650556912f4954f. Exported both with
git archive into this private directory. Cargo home links only the registry
cache. No checkout, index or remote was changed. Read back the contract
and scratch location to Sophie before edits.

Scope is fixed-array ordered traversals in the provider, with checked signed
arithmetic and canonical cyclic validation. Preserve musical policy and
all adopter APIs. No unsafe, dependencies, version or manifest changes.

### CC proposed close · Arc04 Slice01

provider.patch (`provider.patch` in scratch) applies to b6241fab. Verified
`git apply --check`, applied to a fresh export and compared all six files
byte-for-byte. No shared worktree was changed.

| Row | Proposed disposition | Evidence |
|---|---|---|
| S01 | Done | Fixed-array lexicographic permutations, checked integration and differences, cyclic walk, strict signed neighbours and uniform shift. No allocation or unsafe in the operations. |
| S02 | Done | Recursive independent permutation oracle through N=7 (5,914 outputs total), fused exhaustion, 729 widened arithmetic triples, extreme walks and inverse checks. 1,013 nonempty subsets across periods 1–9 checked in descending input order by unit search in both directions. Error precedence, singleton and u32::MAX covered. |
| S03 | Done | README rhythm and free multi-turn examples, public docs and failure/complexity descriptions. NOTICE links verified against historical source and retains both MIT notices. |
| S04 | Done | Stable and 1.91 fmt, denied Clippy/docs, locked debug/release tests and package checks passed after final NOTICE changes. Extracted package external client passed. Logs stable-final.log, msrv-final.log and client.log. |
| S05 | Pending independent review | Sophie owns application and integrated gates. CDC independently verifies the resulting commit. Historical source and scope accounted for below. |

#### Commands

With private CARGO_HOME, CARGO_TARGET_DIR and CARGO_NET_OFFLINE=true,
run the following on stable and 1.91.0 (the latter with the supplied
RUSTUP_HOME).

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --release --test cyclic --test sequence --test finite --test traversal
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features
cargo package --locked --list
cargo package --locked
cargo run --manifest-path "$S/client/Cargo.toml"
git apply --check "$S/provider.patch"
```

Both final matrices exited 0. Each debug run has 1 unit, 25 integration
and 14 doc tests. Each release run has 25 integration tests. The client
uses the stable package extraction, outside the provider source tree.

#### Provenance and boundaries

The historical fork 20c9f2a is by Ozan Kaşıkçı. The ordered stack,
inversion, duality and OTH notation witnesses are later work by Duncan
McGreggor, including c5b8af8, 87f3d08, 478a563 and ed64cf7.
Per-file follow logs and blame are retained. The new operations are
domain-neutral generalisations of the observed ordered calculations.
Neighbour displacements sort a copy, validate with cyclic_gaps and
restore original positions. Singleton motion is a full signed turn.
Walk reduces after each displacement. No one-turn restriction applies.
The initial NOTICE draft used an incorrect historical path. Link targets
were checked with git cat-file and corrected before the final gates.
An initial generated patch used nonstandard prefix names. Prefixes were
normalized and exact application verified. Musical semantics and integration
remain with the adopter and manager.
