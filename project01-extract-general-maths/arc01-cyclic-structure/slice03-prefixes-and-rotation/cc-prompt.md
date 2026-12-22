# CC implementation assignment · Project 01 / Arc 01 / Slice 03

**Issued 2026-12-22.** Accepted read-only adopter `dbd48798122e05040bf69a40ab383f2eb416f09f`; this is the active assignment in the sibling plan. Initial path `arc01-cyclic-structure/slice03-prefixes-and-rotation/cc-prompt.md`, no predecessor. This is a provider implementation assignment when issued.

## Outcome and authority

Add a usable checked dynamic exclusive-prefix operation, explicit standard-slice rotation delegation, pasteable README examples, provenance and continuing CI source. Preserve all existing cyclic behavior. Duncan's Arc 01-only Autonomous Mode selects CDC `/root/cdc` GPT-6.1 Sol High and CC `/root/cc` GPT-6 Luna High, with no substitutions. Manager `/root` coordinates and reproduces final composition. Provider branch remains `release/0.1.x` for all six arcs; only Arc 01 execution is currently authorised. No additional agents or external actions.

Use only `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x`, clean base `cf645966426b5dd5fd81d038263c5b50729db2e5`. The accepted adopter is read-only at `dbd48798122e05040bf69a40ab383f2eb416f09f`. CC owns only the six source/index paths listed in the plan and may commit those exact paths locally. CDC exclusively owns planning and integrates temporary CC reports. Protected main/dyad changes remain untouched. No push, merge, tag, publication or workflow dispatch.

## Required reading and intake

Before dependent edits load complete bounded text, recover truncation and separately record data-query coverage. Put concise extents/queries/conditional triggers plus a source-cited contract readback in the `/private/tmp` close handoff; proceed when coherent under the issued authority.

1. **Required-full:** this prompt, sibling plan and ledger, parent arc plan. **Required-section:** project Scope and authority, Design and extraction rule, Coverage and provenance, Adoption/proof/delivery, Completion/review, and project-ledger introductory evidence rules. Read accepted Slice 01 and Slice 02 CDC verdict/source-identity and unresolved-finding sections. These distinguish accepted base, future adopter migration, package proof and authority.
2. **Required-full:** installed collaboration-framework/rust-guidelines entrypoints and current provider Cargo.toml/README/NOTICE, plus applicable repository instructions. Follow framework required execution/return routes. **Required-section:** complete Rust API-02, EH-01/04/13, PS-11/12 and DC-05 sections cited in the plan and work-verification evidence/row return rules.
3. **Required-section:** at mt-rs f56c915 full `Scale::absolute_intervals`, `Scale::new`, private fields/accessors and Scale Serde; historical H=`20c9f2ad846eb3126106c44b4f8b80bb6873fed3` `src/scale/scale.rs::absolute_intervals` and its recipe constructor. Read complete `quintal/modes.rs::rotate_steps`, OthMode constructor and direct rotation call sites; current literal scale/mode tests. Read current provider lib/cyclic module and existing integration tests so no prior contract is accidentally changed. These are behavioral/provenance witnesses, not authorisation to edit mt-rs.
4. **Required-data:** provider/adopter branch/HEAD/status/worktree inventory and complete provider diff from base; full normal dependency tree and package metadata projection; all 5461 finite words; complete README Rust-fence population compiled/executed; all archive members and relevant source byte comparisons. Trace scale history via rename-aware log, symbol search and blame over old/current paths, naming original authors and full relevant revision witnesses; do not infer origin from licence or last touch. Inspect all CI job commands/matrix/triggers/permissions, not a sample.
5. **Conditional:** a newly binding local instruction or issued correction must be read in full before affected work. Source drift/invariant/API conflict returns to CDC. Earlier research archives are **reference-only**.

Readback must explain n inputs versus n outputs, empty and zero steps, why `[MAX,1]` succeeds but `[MAX,1,0]` fails at output index 2, why raw prefixes differ from one-lap inverse validation, why rotation delegates to std, why uniform recipes deduplicate and why CI source is not a hosted CI pass. No public decision is left for CC to invent.

## Implementation spine

Binding API, algorithm, tests, CI commands and package proof are fully specified in sibling plan sections Source-grounded design, Binding public API and semantics, Concrete delivery and tests, Gates and package boundary. Recommended steps:

1. Expose `sequence::exclusive_prefix_sums(&[u32]) -> Result<Vec<u32>, PrefixError>` and typed non-exhaustive Overflow{index} error. Push the current sum per output; use checked addition only when another output exists. Borrow inputs, preserve output order, allow zero/empty and avoid final unused addition.
2. Add external-import literal/width/error tests plus all 5461 words against independent u64 preceding-slice sums. Run debug/release boundary cases. Demonstrate std slice rotations and repeated/empty policies without a public wrapper.
3. Keep original examples, make README fences directly pasteable and compile/run them all externally. Add prefix/cyclic distinction, rotation delegation and exact scale provenance to NOTICE with verified authors. Keep both MIT notices and current gap credit.
4. Add read-only CI source for stable/exact 1.91.0 running equivalent native checks/package verification; no release job or remote trigger action. Run all local provider gates and a fresh extracted-archive client importing both modules, checking the original rhythm plus new nonwrapping examples and overflow distinction.

Only six files may enter the source commit: `src/lib.rs`, `src/sequence.rs`, `tests/sequence.rs`, `README.md`, `NOTICE.md`, `.github/workflows/ci.yml`. No adopter/old cyclic source edit, dependency/version/edition change or global config. Local names/factoring may vary if every observable contract and proof remains intact. Escalate a binding change first.

## Return and stop

Self-review and commit only those explicit source files. Return assignment/issue identity, exact source pair, intake/readback, S01–S11 attestation, every command/exit including failures, package checksum/extracted metadata, README fence coverage, provenance operation row, source diff/artifact inventory and Slice04 handoff via a temporary report. CDC integrates with attribution and independently reproduces before acceptance. No self-acceptance or later advancement.

Missing required input, prior-slice acceptance, worktree conflict, required failed check or ambiguous public behavior blocks affected work; report to CDC and manager. No separate investigation, source scope expansion or acceptance weakening. Corrections use numbered preserved siblings and the existing five-pass limit.
