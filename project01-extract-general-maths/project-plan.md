---
project: project01-extract-general-maths
status: closed
depends-on: []
blocks: []
related: [music-comp/mt-rs, music-comp/discrete-maths, "mt-rs@0.7.2"]
---

# Project 01 · Extract the general mathematics of music

A composer writes C G D A. As **ordered notes**, these give three ascending gaps of seven semitones. As **points on the pitch-class circle**, they give four gaps of 2, 5, 2 and 3. The same four numbers describe the rhythm of attacks on pulses 0, 2, 7 and 9 in a twelve-pulse cycle. A programmer should be able to compute either kind of gap without knowing what a chord is.

**Outcome.** Deliver a reusable Rust library in `music-comp/discrete-maths` and migrate `music-comp/mt-rs` to use it for as much general mathematics as can be separated, **including inherited implementations**. Give the mathematical questions a home independent of OTH. Keep the existing musical answers observable through the library and the `mt` command.

[Project ledger](ledger.md) · [Closed Arc 01](arc01-cyclic-structure/arc-plan.md) · [Closed Arc 02](arc02-coordinates-and-intervals/closing-report.md) · [Closed Arc 03](arc03-finite-sets-and-transformations/closing-report.md) · [Closed Arc 04](arc04-ordered-stacks-and-voicings/closing-report.md) · [Closed Arc 05](arc05-graphs-of-musical-relationships/closing-report.md) · [Research](../artifacts/README.md)

## Scope and authority

**Accepted and closed on 29 December 2026.** Duncan formally accepted Project01 together with mt-rs Project08. [Closing report](closing-report.md) · [Independent review](cdc-verification.md) · [Ledger](ledger.md). The arc notes below preserve the status at each checkpoint.

**[Arc07 · Full fixes pass](arc07-full-fixes-pass/closing-report.md) closed locally on 24 December 2026.** [Backlog](backlog.md) · [Ledger](arc07-full-fixes-pass/ledger.md) · [Independent review](arc07-full-fixes-pass/cdc-verification.md). At this checkpoint the hosted checks, registry delivery, historical timing scope and project-level acceptance were still open.

**Arc06 closed locally · 24 December 2026.** [Arc06](arc06-assignment-and-optimal-paths/closing-report.md) · [Independent verdict](arc06-assignment-and-optimal-paths/cdc-verification.md). The [full fixes pass](backlog.md) followed the two Arc06 assignments.

[Arc06 authority](arc06-assignment-and-optimal-paths/arc-plan.md) · On 24 December 2026 Duncan authorised both local Arc06s in Autonomous Mode with the same roles as Arc05. Sophie (Astra, /root) owns the programme, arc plans, first handoff, slice oversight, integration and all repository writes and Git indexes. CDC (/root/director5, selected GPT-6.1 Sol High) owns slice design and project coordination and independently verifies CC and the assembled arcs. CC (/root/coder5, selected GPT-6 Luna High) implements in private exports. Feedback flows both ways, with Sophie and CDC assessing proposed changes. Duncan retains CTO decisions. Preserve prompts and up to five numbered corrections per slice. Authority includes local commits, reviews and arc closure. No new push, merge, version change, publication or project acceptance. The [full fixes pass](backlog.md) is first after integration.

**Engineering responsibilities, 24 December 2026.** Duncan, as CTO, sets direction and decides changes to scope or public commitments. Sophie (Astra), VP of Engineering, owns programme coordination across the two repositories, project and arc planning, the first handoff and oversight of every slice. CDC (Sol), Director of Engineering, owns project execution and slice design and advises on project and arc plans. CC (Luna) leads implementation and proposes refinements. CDC and Sophie both review the work and assess feedback. Anyone can raise concerns directly, and decisions and their reasons go back to the person who raised them. For example, CDC and Sophie reviewed the order of tied paths with CC before accepting the provider. These responsibilities continue across the paired plans. Each autonomous run still has its own scope.

**Arc05 closed locally, 24 December 2026.** [Results](arc05-graphs-of-musical-relationships/closing-report.md) · [Independent review](arc05-graphs-of-musical-relationships/cdc-verification.md). The integrated pair `8e6cd52` and `24226d8` preserved every ordered graph path against both references. Hosted CI and publication remain separate.

[Arc05](arc05-graphs-of-musical-relationships/arc-plan.md) · On 24 December 2026 Duncan authorised both complete Arc05s locally in Autonomous Mode. The CTO sets technical direction and resolves scope or public-contract changes. Sophie (Astra), VP of Engineering, owns programme and project direction, these arc plans, first handoffs, slice oversight, integration decisions and all repository mutations. CDC (GPT-6.1 Sol High), Director of Engineering, advises on arc design, owns slice planning and project coordination, independently verifies CC's work and the assembled results, and supplies verification and retrospectives. CC (GPT-6 Luna High) implements in isolated exports and can challenge the design directly. Each role can initiate feedback. CDC and Sophie both evaluate proposed changes, recording decisions with the evidence. Preserve issued prompts and allow up to five numbered corrections per slice. Independent acceptance precedes dependent integration. No further contexts, push, publication, tag, merge, version change, project-wide acceptance or Arc06.

The CTO requires petgraph wherever applicable, including compositions for operations without a direct equivalent. Prefer a backend-independent public API in discrete-maths. The priority supersedes the earlier deferral of petgraph. Preserve published mt-rs semantics, including musical selection, pitch order, stable indices, borrowed neighbours, wire shape, ties and errors.

**Arc04 closed locally, 22 December 2026.** [Results](arc04-ordered-stacks-and-voicings/closing-report.md) · [Independent review](arc04-ordered-stacks-and-voicings/cdc-verification.md). The integrated pair `e715c3c` and `974b11e` passed the native and staged comparisons against mt-rs 0.7.3. Hosted and registry checks remain separate. Autonomous Mode ended with Arc04. Sophie owns the next plan and initial handoff when authorised.

[Arc04](arc04-ordered-stacks-and-voicings/arc-plan.md) · On 22 December 2026 Duncan authorised Autonomous Mode through both complete Arc04s after successful Arc03 CI. Sophie plans the paired increments and first handoffs, owns all worktree and index mutations, and decides integration. CC (GPT-6 Luna High) implements in private exports. CDC (GPT-6.1 Sol High) independently verifies the actual revisions and composition and supplies verification and retrospectives. Use the same named contexts through both arcs. No extra contributors. Local source and planning commits only, including scoped repairs. Preserve each handoff, with at most five numbered corrections per slice. Escalate unresolved design, ownership, compatibility or scope issues. No push of Arc04, merge, tag, version bump, publication, project acceptance or Arc05.

**Arc03 closed locally, 22 December 2026.** [Results](arc03-finite-sets-and-transformations/closing-report.md) · [Independent review](arc03-finite-sets-and-transformations/cdc-verification.md). Provider `b6241fa` and adopter `43427eb` passed the paired native and staged checks against 0.7.3. The registry and hosted gates remain separate. This authorisation ended at Arc03. Sophie owns the next plan and initial handoff when authorised.

[Arc03](arc03-finite-sets-and-transformations/arc-plan.md) · Duncan authorised Autonomous Mode for both complete Arc03s on 22 December 2026. Sophie plans both, initiates handoffs, owns every checkout mutation and Git index, and decides integration. CC (/root/cc, GPT-6 Luna High) implements in scratch. CDC (/root/cdc, GPT-6.1 Sol High) independently reproduces each delivery and the assembled results and writes retrospectives. These are Duncan’s selected roles and settings. Use expedited handoffs with at most five numbered corrections per assignment. Preserve prompts. Local commits and scoped remediation are authorised. Stop at the two local arc closes. No external changes, push, tag, publication, merge, version change, project acceptance or Arc04.

Locally accepted on 22 December 2026 at discrete-maths `26ec9b1` and mt-rs `b932236` against 0.7.3 (`2439924`). [Arc02 close](arc02-coordinates-and-intervals/closing-report.md) · [Independent review](arc02-coordinates-and-intervals/cdc-verification.md). The paired Arc03 plan follows this baseline.

**Direction recorded 22 December 2026, refined above on 24 December.** [Arc 01 is closed](arc01-cyclic-structure/closing-report.md#hosted-ci-and-formal-closeout). Duncan authorised pushing the discrete-maths planning and release branches and verifying provider CI. Both jobs passed. Sophie now owns the planning worktree and index. For each of Arcs 02–06 she personally designs the arc, writes its composition ledger and first slice assignment, verifies readiness and initiates the handoff. CDC reviews the implementation. An arc kickoff does not by itself authorise autonomous execution of every slice.

Migrate mt-rs incrementally on isolated candidate branches. Pin each accepted provider before changing its consumers, test the real callers and carry the verified pair forward. Compare against evolving main before any integration. Keep local development, default-branch integration and releases as separate decisions. All six provider arcs use `release/0.1.x`. No mt-rs push, merge, tag or publication is authorised by this closeout.

**Arc 02 continuation.** Duncan authorised Autonomous Mode on 22 December 2026 through both Arc02 closeouts, including local commits and remediation. This supersedes the earlier Slice01 limit. Sophie owns arc design, opening handoffs, application and Git indexes. CC (/root/cc, GPT-6 Luna High) returns implementation patches and evidence from private exports. CDC (/root/cdc, GPT-6.1 Sol High) reviews independently and records retrospectives. These are the selected settings, with no substitution. Keep two contributors and expedited handoffs with at most five refinements. Stop at both local closes. No push, merge, tag, publish, version bump or Arc03 execution.

**Original Arc 02 authority, 22 December 2026.** Duncan selected Slice 01 dispatch only, with CC (OpenAI GPT-6 Luna High) implementing and CDC (OpenAI GPT-6.1 Sol High) reviewing independently. Sophie authored and issues the first assignment and owns the planning index. CC owns the scoped local provider commit. No substitutions. [Arc 02](arc02-coordinates-and-intervals/arc-plan.md) opens at the accepted pair below. Stop after first-slice review and records. The counterpart is mt-rs Project08 on its planning branch, with new source work on `release/0.8.x`. The preceding GitHub authority was for Arc 01 only.

### Original Arc 01 authority and execution record

Duncan McGreggor is the Operator. On 21 December 2026 he approved this six-arc plan, including `music-comp-discrete-maths` 0.1.0, edition 2024 and Rust 1.91.0, and explicitly authorised **Autonomous Mode through the end of Arc 01 only**. Arc 02 and later execution require fresh authority. His requirement is that **all six arcs accumulate on discrete-maths `release/0.1.x`**; that delivery destination does not extend the current Arc 01 endpoint. Expedited Mode applies within that endpoint, with all ledger, independent review, composition and retrospective gates retained.

The selected Two-Contributor arrangement assigns CDC to context `/root/cdc`, OpenAI Codex **GPT-6.1 Sol, High**, and CC to `/root/cc`, OpenAI Codex **GPT-6 Luna, High**. These are Duncan's explicit choices relayed by managing context `/root`; no substitutions are authorised. The manager owns dispatch and fresh arc-composition reproduction. Model names here record selected assignments, not independent backend inspection. CDC owns architecture within the approved plan, assignment design, slice review and acceptance, progression, retrospectives and the sole canonical planning index. CC owns source implementation and scoped local source commits. CC returns reports by message or temporary handoff; CDC integrates them with attribution. No CRC or additional agents are selected.

**Initial execution preflight (preserved).** Planning is `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning` on `planning`, initially `ce88aa382508939918067b4684ae248fa2d6729c`, owned exclusively by CDC. Provider is `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x`, `release/0.1.x` at `9953e60e3bb129e6431753d3e30333b573b16067`, clean on issue. Adopter is `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/discrete-maths-arc01`, `project01/discrete-maths-arc01` at `f56c915b2afe715f7f21c0fb4fca24e4669d2d60`, clean on issue. CC is the sole source writer when assigned; CDC checks stable committed identities between assignments. The mt-rs owner checkout at `40a54cb62ec55cbb40b934b61bc6ea4488fc3a64` contains unrelated dyad work and remains protected. No resets, cleaning, index operations or implementation there. Revalidate actual branch, HEAD, dirty state and ownership at each handoff.

**Accepted Arc 01 pair and endpoint (2026-12-22).** Provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314` and adopter `f2e07bba0cd460184f3bd1da4ebb594b2edda131` are independently accepted through all four slices and formal Arc 01 closure. The manager `/root` accepted planning assembly `66b23b4880e51a8da0895388348980ebb83b30c5`; see the [attributed final verdict](arc01-cyclic-structure/closing-report.md#independent-final-verdict). Both reserved source worktrees are clean/read-only and no CC work remains. CDC retains the planning/index record. P01 is done; P02–P16 and whole-project acceptance remain open. Authorised execution stops here: no Arc 02 or external release action. All six provider arcs retain the release/0.1.x destination. Normal unpatched package verification still fails on unpublished provider; staged/extracted success is separately proved.

Authority includes scoped local source and planning commits, implementation, corrections, independent slice reproduction and Arc 01 closure. **No pushes, merges, tags, publication, remote mutations or external workflow dispatch.** Provider CI source can be authored in Slice 03; an actual remote run remains unauthorised. CDC records slice reproduction in `cdc-verification.md`; the manager arranges a fresh independent Arc 01 composition check. Duncan retains material architecture/scope/acceptance decisions and all release gates. Preserve issued prompts, all rows, original failures and a maximum five refinement passes. Stop at the Arc 01 endpoint even if the next arc is prepared by the roadmap.

The [design direction](../artifacts/06-library-direction.md) and [source inventory](../artifacts/03-mathematics-in-mt-rs.md) at planning commit `2a4e18fa488d8aaf368f76e24c53edaeb0dc21fb` establish intent and the initial evidence. Preserve the planning branch independently of source histories. The package and development route, provenance, native gates and staged-versus-registry distinction below remain binding.

| Original input pin | Commit and historical use |
|---|---|
| New library | `9953e60e3bb129e6431753d3e30333b573b16067` on discrete-maths main. README, MIT licence and ignores only. No Cargo package yet. |
| First adopter | `f56c915b2afe715f7f21c0fb4fca24e4669d2d60` on mt-rs main. Rust source matches 0.7.2 at `df9fab8e69cd0fbfac0f8b19b6918215a60b3fcb`. Use a clean worktree at the pin. Local changes observed in Makefile and README.md are outside this plan. |
| Inherited witness | `20c9f2ad846eb3126106c44b4f8b80bb6873fed3`, the direct parent of the first Duncan-authored first-parent change `c89d49a`. This identifies a local history boundary. Authorship of individual functions still requires tracing. |
| Continuity | The Rust tree was reorganised at `cc84e276eb36f18762acf8f76483a12920c76f2d`. Follow earlier paths through renames, splits and later rewrites. Preserve the original Git witnesses and credit all contributors identified for moved material. |

## Design and extraction rule

Use one library crate at the discrete-maths source root. Duncan approved the package name `music-comp-discrete-maths`, initial version `0.1.0`, Rust edition 2024 and minimum Rust version 1.91.0 on 21 December 2026. The Rust import is `music_comp_discrete_maths`. Registry name availability and publication remain unverified. The current mt-rs crates keep their edition, import paths, error types and features. Start with the standard library. A dependency earns its place by implementing a defined operation.

```text
mt CLI → music-comp-mt → music-comp-discrete-maths → general dependencies
                               ↑
                 independent rhythm client
```

**Move a mathematical operation when its inputs, outputs and laws can be stated independently of the caller's musical decisions.** A single caller can justify extraction. Prefer a clear finite domain over an unbounded trait hierarchy. A library with no knowledge of a named scale, chord spelling, MIDI device or OTH family should be able to own the calculation. A reusable music-specific domain may still qualify. Give the caller its musical policy through inputs or an adapter. Keep names, parsing, preferred spellings, tonal judgements, physical register policy, domain errors and wire contracts in mt-rs. A genuine standard-library operation can be adopted directly. Avoid a parallel wrapper library for primitive operators.

For each operation discharge one of four cases in the owning slice's ledger or close record.

1. **Extract and adopt.** Name the old symbol, new API, live callers and removed production computations. Show the same result through a real mt-rs caller and a library-only example.
2. **Delegate.** Cite the equivalent standard or upstream operation, its domain and the evidence that replacing the custom algorithm works.
3. **Retain.** Show the irreducible musical rule, absence of an algorithm, or existing primitive that would merely be renamed. For a mixed function split out the general part first. Give a concrete witness for every contested retention.
4. **Unresolved.** Give the obstacle, owner, consequence and re-entry condition. Missing time, difficult provenance and a passing old test do not justify retention. A viable extraction left unresolved blocks the original completion claim unless Duncan explicitly amends it.

In the owning close record, use one line per operation with a stable key, current path and symbol, historical witness, mathematical law and domain, disposition, provider destination, all use sites, parity evidence and residual reason or owner. Link related use sites to that key. A file without a candidate gets a short disposition, such as error definitions only. Assign each historical module a surviving counterpart or identify the removal commit. This gives a later reader a way to audit what stayed behind without creating a second project tracker.

Count unique operations and reconciled use sites. Report extracted, delegated, retained and unresolved separately, including the inherited subset. Neither a line-percentage target nor a second copy of a function demonstrates success. Inspect signatures, bodies, tests, re-exports, examples, generated data and private call sites. After each move check for residual parallel implementations. Keep independent small reference computations in tests where they can falsify the production code.

## Coverage and provenance

Recreate the populations with `git ls-tree -r --name-only REV` in mt-rs. At the pinned current revision, **153 Rust files** comprise 70 core source, three CLI source, seven example/support, 72 library test and one CLI test file. At the inherited witness the corresponding historical population is **65 Rust files** across 40 source, seven examples and 18 tests. These figures describe files, not algorithms. Keep the two populations separate. Assign every current source and example file an owner below, including error-only and re-export modules. Tests are behavioural witnesses and may contain reusable helpers. Check any newly discovered executable paths, generated code and source drift before final reconciliation.

Historical coverage means tracing the surviving and transformed mathematics from the original fork. Compare every inherited source module to a present owner, replacement or evidenced removal. Record retired WASM and playback implementations as historical where absent. If a generally useful algorithm survives only in a deleted path, bring the specific candidate to Duncan for a scope decision. Do not resurrect whole deleted products. A new implementation of a corrected formula must keep the current contract.

| Inherited witness | Current owner below `crates/mt/src` | Specific decision to prove |
|---|---|---|
| `src/chord/chord.rs`, `Chord::from_string` | `chord/mod.rs`, same method | Ordered positive gap. Equal endpoints yield 12, even when the pattern is rejected. Keep the parser and quality vocabulary local. |
| `src/scale/scale.rs`, `Scale::absolute_intervals` | `scale/mod.rs`, same method | Exclusive prefix sums including zero, excluding the terminal octave. Descending scales retain their ascending recipe semantics. |
| `src/note/pitch.rs` and `src/note/key_signature.rs` | `note/pitch.rs` and `note/key_signature.rs` | Extract signed residue, displacement and relative offsets. Preserve letter choices, direction and their tables. |
| `src/interval/interval.rs`, `Interval::invert` | `interval/mod.rs` | Separate modular complement from the explicit 12 → 12 octave convention. Exercise 0, 7, 12, 24 and extreme raw values. |
| `src/note/note.rs`, `src/chord/*`, `src/scale/*` and support | `note`, `chord`, `scale` and `interval` | Trace coordinate conversions, indexed traversal, templates and supporting code even where the later API changed. Preserve the current signed sound and error boundaries. |

For every transferred unit record original repository, full revision, source location and symbol, relevant earlier commits, people, transformation (copied, adapted or independently implemented), destination and licence handling. Use `git log --follow -- PATH`, `git log -S 'symbol' -- OLD NEW`, `git blame -C -C` and `git show REV:PATH` together. A last-touch author alone cannot establish origin. Preserve history links across repositories and retain full attribution on imported code. The existing MIT texts carry different notices, 2020 Ozan Kaşıkçı and 2026 music-comp. Keep both where applicable, including the full original notice and permission in distributed copies. Verify the archive itself. Any larger upstream history import needs an agreed method before proceeding.

## Arc roadmap

The order is a delivery sequence. Dependencies in the last column are the actual capabilities needed. Each arc ships usable mathematics and its relevant musical adoption on coordinated candidate branches. Only the next arc has a detailed plan.

| Arc | Capability and delivery destination | Required inputs and acceptance example |
|---|---|---|
| [01 · Cyclic structure](arc01-cyclic-structure/arc-plan.md) | Positive gaps, circular steps, reconstruction and prefix offsets in discrete-maths. Replace the inherited chord and scale computations and the two OTH step computations. Establish the package and adoption route. | Pinned inputs above. First usable library increment is Slice 01. First mt-rs adoption is Slice 02. Check C G D A both ways and the matching rhythm. |
| 02 · Coordinates and interval arithmetic | Signed residues, cyclic displacement, coordinate decomposition, complement and safe translation. Adopt in note, interval, scale, chord, key signatures, spelling calculations and harmonizer input conversions. | Accepted cycle conventions and package route. Check B♯3 and C4 sound alike, C♭4 sounds as B3, distinct spellings survive and MIDI failures stay checked. |
| 03 · Finite sets and transformations | Extract finite normalisation, rotation and tie selection, interval-class counts, subset relations, group actions, orbits and repeated template searches. Apply in set_class, harmony, analysis, neo_riemannian, chord and scale identification, OTH group, orbit, modes and parent matching. | Residues and rotations. Exercise all 4,096 twelve-class subsets where applicable, empty/symmetric inputs, T/I orbits and all major/minor PLR cases. Retain Forte, quality, Roman numeral and PLR musical policy. |
| 04 · Ordered stacks and voicings | Extract general traversal, reversal/complement, displacement differences, projection, cyclic lifting, order and permutation logic used in quintal, quartal and oth. Keep the stack domains, symbols, voicing selection and musical checks local. | Accepted coordinate and set operations. Recover 252 generators per family, 228 sets, 2,016 names and the exact eight orders per set. Distinguish uniform octave shift from independent respacing. |
| 05 · Graphs of musical relationships | Separate general graph construction, adjacency storage, BFS, all distances, geodesic counting and enumeration, passing points and normalised betweenness from BaseSpace, quartal views and example analysis. | Accepted finite identities, stable chord indices and legality predicate. Reproduce all 51,984 ordered distance/count pairs, ties, diameter 8, centre size 54 and vertex scores. Preserve deterministic public order. |
| 06 · Assignment and optimal paths | Extract physical L1, minimum assignment, cost accumulation and top-K layered reconstruction. Apply in voice_leading, harmonize and remaining counterpoint, figured_bass, CLI and example computations. Deliver the integrated consumer, runnable examples and package pairing. | Accepted numeric, set and voicing operations. Graph outputs needed for combined examples only. Check deterministic enharmonic ties, duplicates, missing layers, equal-cost paths, overflow and musical replay. |

The owning arc inspects all subordinate files, not just named functions. Arc 01 owns package roots, integration plumbing and the first history comparisons. Arc 02 owns residual foundational modules. Arc 03 owns set, rule and action modules. Arc 04 owns residual quartal, quintal and OTH code except graph and optimisation work. Arc 05 owns graph examples and views. Arc 06 reconciles all remaining CLI, example/support and cross-family paths, including any reassigned findings. Every arc updates the project ledger's coverage evidence with the actual disposition records. Escalate missing ownership when discovered.

## Adoption, proof and delivery

Use clean, dedicated source worktrees at recorded revisions. Coordinate one writer per affected worktree. Keep implementation and published examples in source. Keep planning on this orphan branch. For cross-repository work take the provider change first, then its consumer diff as a separate slice when necessary. Record both Git identities and every required build input. Re-evaluate drift before accepting or integrating a pair.

**During development** use a normal versioned dependency in `crates/mt/Cargo.toml` and an explicitly supplied, disposable [Cargo patch](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html) for the chosen local provider. Resolve and inspect the candidate lock and `cargo metadata` from the consumer root. Check the actual package ID, manifest path and dependency tree. Do not apply a developer-wide override, commit a machine-specific path, or treat a locally patched lock as a release lock. Give reviewers exact commands for the pair and a clean reproduction outside the original checkouts.

**For package proof** build the provider archive first and test an external rhythm client against the extracted archive. Before registry availability, use an isolated staging workspace containing the provider, mt and CLI sources from the recorded pair, with versioned intra-workspace paths for packaging only. Record that manifest delta and use [Cargo workspace packaging](https://doc.rust-lang.org/cargo/commands/cargo-package.html) to verify the normalised archives and extracted consumers. Validate archive contents, notices and external imports. Staged success proves the staged pair only. A real failure of the separate repository's package gate remains visible. Reconcile dependency source changes and rerun the unpatched native gate before release. If staging cannot faithfully represent a contract, hold the affected claim and escalate.

**Release boundary.** The project aims at an independently accepted, reproducible source pair and validated staged packages. Merging into default branches, pushing, tagging and publishing are separately authorised. Before an unpatched registry-dependent mt-rs integration, the provider must be available at the chosen version. Refresh the consumer lock against the actual registry, check source and checksum, then rerun unpatched builds, `make package-check` and downstream installation. The [Cargo dependency rules](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) distinguish a local path from registry resolution. Duncan owns any release decision. No merge of a consumer that requires an undocumented patch.

**Proof on each affected increment.** Compare pinned old outputs with the new public path, using independent arithmetic or exhaustive tiny cases as a second witness. Preserve documented errors, input ordering, failure precedence, public paths, Serde validation, deterministic ties, features, CLI output, documentation and examples. Review diffs and call paths to prove ownership moved. Keep meaningful failures and recheck affected evidence after changes.

- Provider gates include formatting, warnings-denied Clippy and rustdoc, unit, integration and documentation tests, Rust 1.91.0, package extraction and an external consumer.
- Use mt-rs's committed `CLAUDE.md`, `Makefile` and `.github/workflows/ci.yml` for the applicable native checks. Run workspace all-features and isolated library default, midi, serde and midi+serde tests with `--locked` on stable and 1.91.0. Keep `make lint`, `make docs`, `make coverage-check` (90% line floor), package checks and the existing platform matrix. Record actual CI separately from local results. Explain blocked registry or runner checks accurately.
- The [archived replay](../artifacts/reproduce.sh) explicitly pins predecessor commits. Run it unchanged for baseline evidence. On the candidate, compile the same [enumeration](../artifacts/check-harmony.rs) and [transport](../artifacts/four-returns/transport.rs) against the actual candidate library in scratch, with the candidate dependency directory. Compare all 49 rows and regenerated MIDI bytes to the originals and run the strict reader. Record the exact pair and build paths. A predecessor pass proves nothing about the candidate.

## Completion and review

The [ledger](ledger.md) governs completion. All six capabilities must compose in one pair, with a standalone client, real downstream use, traceable inherited coverage and a final accounting for every remaining calculation. Reconcile all exclusions and changes to scope. Arc05 owns petgraph adoption wherever possible. Future work includes filling gaps unrelated to current callers, general transport/gauge APIs, upstream contributions and extended pedagogy. Preserve a backend-independent interface and consult [the graph comparison](../artifacts/05-rust-library-survey.md) during extraction. Use petgraph first and document each remaining gap. Preliminary research remains exploratory.

CC supplies per-row evidence and `closing-report.md` as proposed completion. CDC independently reproduces and records slice review in `cdc-verification.md`. CDC assembles the arc close with a fresh independent context or Duncan checking composition. Project completion requires independent system review and Duncan's explicit acceptance. Preserve each issued prompt, name a new `cc-prompt-iterationNN.md` for corrections, and stop at five refinement passes for re-scoping. Each close compares delivered scope with the originating commitments, reports omissions and updates the parent by dated amendment. Do not create success records in advance.

## Paired project acceptance · 29 December 2026

Duncan authorised the [Autonomous Mode review](artifacts/acceptance/assignment.md) through the technical verdict on P07–P16 with mt-rs Project08. DM-05 and MT-05 move to Project06 · Rhythm and Musical Time. No change to active extraction scope. Duncan formally accepted both projects after independent review. P16 is complete. The MT-08 guide correction landed on release/0.9.x in [0b50f666](https://github.com/music-comp/mt-rs/commit/0b50f66674f48339b1c13230216ac80bb2d8be00).

## Version History

- **v1.26 · 2026-12-29.** Recorded Duncan’s formal acceptance and closed all 16 criteria. Preserved the Project06 timing deferral and recorded the verified MT-08 correction.

- **v1.25 · 2026-12-29.** [Technical review](closing-report.md) completed on both release pairs. Original migration proposed for acceptance. Duncan retains the decision. MT-08 records later guide drift.

- **v1.24 · 2026-12-29.** Open the paired review. Preserve the original 0.1.x and 0.8.x migration pair separately from the latest releases.

- **v1.23 · 2026-12-29.** [Reader documentation](arc08-release-documentation/closing-report.md) completed locally at `28aeffd` for [DM-11](backlog.md#dm-11-readme-and-introductory-how-to). Earlier project verdicts stand. Live links and registry verification remain release work.
- **v1.22 · 2026-12-24.** [Paired repairs](arc07-full-fixes-pass/closing-report.md) closed locally at 2f32bf2 and e048196. Preserve the six extraction verdicts and the open project gates.
- **v1.21 · 2026-12-24.** Duncan authorised the paired remediation pass after green Arc06 CI. Keep the six original arc verdicts and project gates.
- **v1.20 · 2026-12-24.** [Arc06](arc06-assignment-and-optimal-paths/closing-report.md) · [Independent verdict](arc06-assignment-and-optimal-paths/cdc-verification.md). All six arcs closed locally. Start the [paired fixes pass](backlog.md) before new feature work. Registry, hosted checks on these revisions and independent project acceptance remain open.
- **v1.19 · 2026-12-24.** Opened the final extraction arc. The next priority is the [full fixes pass](backlog.md) across both libraries after integration.
- **v1.18 · 2026-12-24.** Closed Arc05 locally and accepted P05 after independent review of the petgraph migration.
- **v1.17 · 2026-12-24.** Opened Arc05 with petgraph required wherever applicable.
- **v1.16 · 2026-12-22.** Closed Arc04 locally with ordered stacks and physical voicings independently verified. Accepted P04.
- **v1.15 · 2026-12-22.** Opened [Arc04](arc04-ordered-stacks-and-voicings/arc-plan.md) after both Arc03 release workflows passed.
- **v1.14 · 2026-12-22.** Closed Arc03 locally with the paired finite-set migration verified and P03 accepted.
- **v1.13 · 2026-12-22.** Opened paired Arc03 after the hosted Arc02 checks.

- **v1.12 · 2026-12-22.** Closed Arc02 locally with independent review of the source and staged archives. Recorded the registry and hosted checks still outstanding.

- **v1.11 · 2026-12-22.** Both Arc02s authorised through local closure.

- **v1.10 · 2026-12-22.** Arc 02 Slice 01 independently accepted at `3c874e9`. The signed operation is ready for Project08. Further execution awaits a new handoff.

- **v1.9 · 2026-12-22.** Sophie opened Arc 02, issued only its first slice and linked the separate mt-rs migration project.

- **v1.8 · 2026-12-22.** Provider CI passed after the authorised pushes. Duncan assigned Sophie the planning and kickoff of every remaining arc and confirmed incremental adoption.

- **v1.7 · 2026-12-22.** Arc 01 independently accepted at `03df7dc` + `f2e07bb`, reviewed assembly `66b23b4`; A01–A10 and P01 done. P02–P16 remain open, source/staged acceptance is not publication, and execution stops at the authorised endpoint. No next arc opened.
- **v1.6 · 2026-12-22.** Arc 01 Slice 04 accepted final pair `03df7dc` + `f2e07bb`; all four child slices complete with native/music/staged/extracted proof. Provisional arc close is awaiting the manager's final verdict, so P01 and whole-project gates remain open. No scope expansion or later-arc start.
- **v1.5 · 2026-12-22.** Parent-record coherence check distinguished preserved initial inputs from current accepted inputs/active final assignment and aligned the project-ledger header. Restored an issued Slice 01 link through a compatibility anchor, without editing any prompt or contract.
- **v1.4 · 2026-12-22.** Arc 01 Slice 03 accepted provider `03df7dc`, with raw-prefix source and locally checked CI commands; no hosted CI claim. Final adopter slice now uses this exact provider, retaining the fixed closed-cycle inverse for OTH and all final pair/release gates.
- **v1.3 · 2026-12-22.** Arc 01 Slice 02 accepted adopter `dbd4879` with provider `cf645966`; mathematical scope unchanged. Nested Cargo requires a disposable-home subshell rather than wrapper-only CLI config. Normal unpatched package gate reports missing provider; final staging and release gates remain distinct.
- **v1.2 · 2026-12-21.** Arc 01 Slice 01 accepted provider `cf645966` with no scope change. Slice 02 adopts this exact local package; registry/remote/integration gates remain distinct.
- **v1.1 · 2026-12-21.** Operator approved the plan and Arc 01 Autonomous Mode, exact role/model choices and local commits. Recorded stable ownership, protected adopter main and all-six-arcs `release/0.1.x` destination. No external action or later-arc execution authorised.
- **v1.0 · 2026-12-21.** Initial six-arc proposal drawn from the archived research and the inherited and current sources. Arc 01 and its first slice are prepared for review. The package name, initial version, Rust edition and minimum compiler version are approved. Implementation and delivery acceptance remain open.
