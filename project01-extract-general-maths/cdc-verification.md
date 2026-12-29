# Project01 · Independent system verification

CDC `/root/cdc`, 29 December 2026. This is the independent review of Project01 P07–P16 and the paired Project08 P07–P09, under the [assignment](artifacts/acceptance/assignment.md). Sophie coordinates and assembles; CC supplies proposed musical evidence; CDC checks the assembled system independently. Duncan alone can accept either project.

**Technical verdict: the original extraction and migration meet P07–P15 at the released 0.1.0 / 0.8.0 pair, with the authorised timing deferral. The common musical contract also survives the 0.2.0 / 0.9.0 pair.** Fourteen newer field-manual source targets are inaccurate and remain an explicit MT-08 documentation follow-up. This is not acceptance of every newer feature, complete current-documentation accuracy or Duncan’s project decision. P16 remains open for his decision.

## Exact subjects and independence

| Subject | Immutable revision |
|---|---|
| Inherited witness | mt-rs `20c9f2ad846eb3126106c44b4f8b80bb6873fed3` |
| Original planning reference | mt-rs `f56c915b2afe715f7f21c0fb4fca24e4669d2d60` |
| Musical compatibility reference, 0.7.3 | mt-rs `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef` |
| Released migration, 0.1.0 / 0.8.0 | discrete-maths `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae`; mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` |
| Continuity, 0.2.0 / 0.9.0 | discrete-maths `8aa82260acb8352100c041dd85f25df7531a9b37`; mt-rs `f52038140b11a9008de622356bb6ddf3116bdc36` |

Planning began at `e7c1f57d199e4ef99644dc76840e07fdd5c6ee5c` and `e9c4c194a9fc67af2cb9f08e99a1a0a168ef3fb2`. I inspected live worktrees, project plans/ledgers/backlogs, all six extraction registers, Arc07 repairs, successor operation/population records, required repository instructions and collaboration/Rust guidance. Relevant earlier arc retrospectives were read for the separate project retrospective. I did not rerun every historical child gate or assert that rewritten successor tests have identical bodies.

My exports, targets, executable oracles and outputs were independent of CC’s builds, in `/private/tmp/cdc-paired-acceptance-0MGTLX`. Source came from Git archives. Consumer builds used `--locked --offline` and the normal registry provider, whereas CC’s scratch used a source patch. Provider source and actual unpacked registry archives received separate independent oracles. No protected checkout, source branch, Git index, release or remote was changed by CDC. The executor’s configured symlinked writable root prevented ordinary sandbox startup; escalated commands were limited to authorised reads and private scratch work.

The [review methods](artifacts/acceptance/README.md), named coordinator logs and [CDC evidence directory](artifacts/acceptance/cdc-evidence/README.md) preserve attribution. The directory contains Rust probes, concise result logs, first harness failures and successful reruns. Detailed native logs and raw transcripts remain in private scratch and are reproducible from pinned sources.

## Independently reproduced evidence

**Native builds.** Twenty-eight test gates passed with denied warnings: both provider releases on Rust 1.95.0 and 1.91.0; each adopter on both compilers with workspace/all features, library default, no defaults, MIDI, Serde, and MIDI+Serde. These are overlapping configurations, not 28 independent behavior populations. My release builds separately compiled baseline and both adopters, including binaries and examples, into distinct targets.

**Fresh provider oracle.** I wrote independent expectations before relying on inherited replay results. The same Rust program passed against each provider source export and each actual extracted registry provider:

- All 1,024 simple five-vertex graphs, 25,600 ordered endpoint pairs: brute-force simple-path enumeration checks distances, multiplicities, complete shortest-path sets, strict passing points, finite eccentricities/centre/diameter and normalised centrality. Disconnected graphs, isolates, duplicate edges, self loops and invalid endpoints are covered. This compares path sets; the separate musical replay checks the prescribed public path order.
- All 1,022 subsets over periods 1 through 9: independently constructed T/I images, interval-class counts and minimum-span ordering, including empty and symmetric cases. Extreme signed actions and carry reconstruction use widened arithmetic; circle distances cover periods 1 through 31.
- All 15,625 pairs of three-coordinate lists from five signed values: independent six-permutation minimum assignment; unequal lengths and representational extremes check errors and overflow.
- All 65,610 combinations of a three-layer, two-candidate graph and K: absent edges and tied weights checked against complete Cartesian path enumeration ordered by cost and reversed candidate indices. Empty layers and overflow are adverse controls.

The initial oracle did not compile because I mistyped the HalfTurn variants and left an integer type ambiguous. Those harness-only errors were corrected and preserved; no library repair was involved. A separate replay initially omitted the external provider needed by actions.rs; explicitly linking it fixed the harness. These are not product failures.

**Public musical contract.** Ten archived Rust oracles were compiled against my separately built 0.7.3, 0.8.0 and 0.9.0 libraries: dyads, coordinates, spelling, finite music, actions, stack identities, musical rankings, graph proof, music6 and wire. Every candidate output matched baseline bytes. The full dyad comparison covers 20,736 ordered inputs and distinguishes 1,824 stack readings, 696 borrowed-dyad readings and 18,216 rejections. Other populations include all 4,096 subsets, 2,016 names, 5,472 orders, 1,824 accepted orders, physical/register boundaries, complete small harmonisations, 51,984 musical graph pairs and all 2,101,092 shortest paths. See the original sources for each overlapping population and their explicit assertions. The action probe directly links the provider alongside baseline; the fresh provider oracle supplies a separate mathematical witness.

Matched output fingerprints include graph `a2e78b85fc5e88ed4774904b3892cf248dc2ae55903cf0ec6dbeb8a24c9c464b`, dyads `df6ec3d38cadf7b1706478d4600b1e9fc334d8093afaf6234da4ae5a6c9ad6cd`, coordinates `dac5e498eacad6586d345a664869fd08e79a1a5bc497907c569f66c8791f756c` and wire `c6220afabf58761f97c6f3c96365c831781d66622c2ba7cb0eded277b4978ca6`. The evidence directory records all ten hashes.

**Original demonstration.** I independently compiled the original check-harmony.rs and transport.rs against each of my three builds. Each produced 228 vertices, 600 undirected edges, all 9,600 directed voicing checks and the original 49-row walk. CC’s Rust replacement renderer was reviewed against the preserved renderer, then run on each freshly generated walk. All three regenerated the original 698-byte MIDI with SHA-256 `31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0`. The original strict midly reader was compiled against each generated file: 13 attacks per voice, 52 total, paired releases and cutoff tick 32640 passed. My separate pitch, onset and cutoff corruptions were rejected. The old Python helper was read as evidence and never executed. This establishes exact content, not a listening or aesthetic judgment.

**Reconciliation of others’ evidence.** I read CC’s initial report and requested explicit original P11/P12 populations through Sophie. [Correction 1](artifacts/acceptance/cc-prompt-iteration01.md) and its retained addendum supply them. My independent API, dyad, original transport/MIDI and wire runs reproduce the substantive corrected claims. CC’s CLI, newer musical study and five example MIDI comparisons are separately attributed reviewed evidence, not additional CDC executions. New Four Returns/transport APIs are intentional additions and do not replace the original replay.

I inspected the coordinator’s package and lineage runner assertions and independently reran the latter against the actual registers and release trees. Package checks compare all shipped Rust files, original manifests, README, licence/NOTICE, VCS identity, archive checksum/registry state and lock chaining. My exhaustive standalone consumers additionally ran against both extracted provider archives. Registry identity, installations, literal reader programs, full lint/docs/package/coverage and hosted jobs are reconciled from the coordinator’s named logs; I do not claim to have independently executed those entire matrices again. Coverage was 97.10% for 0.8.0 and 97.01% for 0.9.0. All eight reviewed push runs passed at their exact tag commits. The current Linux-only platform choice and earlier Windows/Intel-macOS jobs remain distinct.

## Ownership, counts and source lineage

The inherited population is 65 paths: 37 successor records, 22 MIDI retirements including two integration tests, and six WASM retirements. The retirement commits are actually checked, rather than inferred from absent files. The original reference has 153 paths, 0.7.3 has 155, the six-arc/fix trees 161, the released migration 167 and current 0.9.0 195. Provider releases have 20 and 42. The successor [population and operation records](artifacts/acceptance/README.md#p0709--what-moved) dispose later additions; the 161-row Arc06 register alone would not cover these releases.

I independently traced inherited bodies with blame: Reece McMillin’s chord distance/quality body at `4eb377a`, Ozan Kaşıkçı’s error revision `fbabefa` and signed-pitch arithmetic `ceff723`, Tim van Cann’s prefix `8e35eb6`, and Henry Sloan’s natural pitch table `b7b277b`. The later crate move and Duncan’s corrected arithmetic are recorded separately. Both actual provider notices retain the full inherited MIT notice and named origins. Shipped-source assertions and manifests, rather than the presence of an installed executable, establish notice custody.

### Counting convention

A **site** is a former production function performing one operation, not every downstream forwarding caller. An arc key is a historical decision, not necessarily a new mathematical law. The rows below preserve their original boundaries; **do not sum them into a unique-operation or percentage claim**.

| Arc | Extracted/newly adopted keys | Delegated keys | Retained keys | Live unresolved |
|---|---:|---:|---:|---:|
| 01 | 3 | 1 | Inline policy reasons, no separate retained-key subtotal | 0 |
| 02 | 3, including reused prefix | 2 | 3 | 0 |
| 03 | 17 | 5 | 10 | 0 |
| 04 | 8 | 2 | 8 | 0 |
| 05 | 11 | 5 | 6 | 0 |
| 06 | 4 | 1 | 8 | 0 |

The key tables name each retained reason and actual caller. Arc02 has 28 adoption sites across 24 functions; Arc03 has 32 adoption, 12 delegation and 22 retention sites; Arc04 22/8/28; Arc05 13/7/13; Arc06 7/1/10. These site populations also overlap across increments and must retain their own counting rules.

For a deduplicated **destination register**, count a callable mathematical query/action once, regardless of how many keys or callers use it. Include the finite equality contract; exclude constructors/accessors used only to carry invariants or expose stored values, error adapters, result getters and test implementations. Count distinct public graph queries separately even when they share a kernel. This yields **46 destination entries**, not 46 independently implemented algorithms:

| Family | Distinct destinations represented by the six-arc migrations |
|---|---|
| Cyclic · 5 | forward_gap; forward_distance; translate_with_carry; cyclic_gaps; points_from_gaps |
| Sequence · 1 | exclusive_prefix_sums |
| Finite · 14 | CyclicSet contains, is_subset, translated, reflected, normal_order, prime_form, interval_class_counts, orbit, translated_containing and equality; distinct_rotation_indices; combinations; single_exchange; rooted_steps |
| Traversal · 6 | index_permutations; walk; integrate; differences; neighbour_displacements; uniform_shift |
| Graph · 16 | from_predicate; neighbors; degree; degree_distribution; is_connected; distances_from; distance; eccentricity; diameter; center; shortest_paths; distances_and_counts_from; passing_points; betweenness_centrality; arcs; two_step_walks |
| Optimisation · 4 | positional_l1; rank_assignment; add_cost; top_k_layered_paths |

This register identifies shared destinations, not a grand tally of extraction/delegation/retention decisions. SQ-PREFIX is reused in Arc02 and finite reconstruction; CY-DISTANCE and CY-TRANSLATE recur in finite/stack adapters; graph delegation uses petgraph; Arc06 O2 reuses positional_l1. Subsequent Project02/09 work replaces additional mixed computations with generic geometry, choice, actions, indexed paths and sequence operations. The released pair includes that work. Its separate operation map was inspected to ensure earlier retention did not conceal a surviving duplicate engine. These later APIs are outside the 46-entry historical register.

The conservative direct inherited extraction subtotal is **four laws at 11 source sites**: ordered positive gaps and raw scale prefixes (two sites), signed translation/carry (eight direct predecessors), and interval complement via canonical forward distance (one). Arc02’s nine excludes the already counted prefix. Native residue and ordering remain two delegated groups at six historical source sites; the two inherited rotation sources reappear in Arc03 and are not added again. Four keyed retained policy groups are register, interval interpretation, chord vocabulary and mode-to-recipe selection. Parsing, error/display types and retired product files have path-level dispositions rather than invented algorithm counts. Stack, graph and optimisation implementations were introduced after the inherited witness and contribute zero direct inherited operations here.

Maximum defensible extraction is a bounded source judgment, not a numerical percentage: the final provider owns general cyclic/set/traversal/graph/assignment/path laws; musical spelling, admissibility, selected quartal versus dual traversal, register policy, recipes, labels, wire validation and SMF field policy remain in the adopter. Native arithmetic/lookup/slice operations need no wrapper. Current adapters and successor audits show no remaining parallel coordinate, set, graph or ranked-path engine in the reviewed migration domains. The two retired timing operations are not silently marked done: Duncan explicitly deferred DM-05/MT-05 to Project06, with checked ratio/rounding/tempo/overflow design as re-entry work. No Project06 kickoff is authorised here.

## Per-row disposition

| Row | Independent disposition and proof |
|---|---|
| P07 | Verified: complete inherited/current joins, real retirement diffs, later additions and source owners reconciled. |
| P08 | Verified within amended scope: source/operation trace, normalised destination register, conservative inherited subtotal, real callers and independent oracles. No unresolved live migration operation established. |
| P09 | Verified: contribution-chain spot checks plus complete inherited notice, exact source/package custody and separate own licence. |
| P10 | Verified: provider-only source and extracted consumers; metadata/lock/tree and installed-consumer logs show the intended acyclic dependency direction. |
| P11 | Verified for the specified populations: independently rebuilt old/current public transcripts, full graph paths, boundaries, finite actions, order, wire and small exhaustive music; CLI evidence reviewed and attributed. |
| P12 | Verified independently: original probes, 9,600 transport checks, 49 rows, 52 attacks, exact regenerated MIDI and strict adverse controls. |
| P13 | Verified: own dual-compiler test matrix and release builds; reconciled full native, packages, registry locks, installations, coverage and exact hosted push results. Historical failed/limited gates remain preserved. |
| P14 | Verified for the original 0.8.0 delivery and documented public route. Current reader programs still pass, but 14 source targets in current guides 06/07 are inaccurate. MT-08 remains open; its tested planning patch is not a released repair. |
| P15 | Verified: six capability closes, repairs, follow-on source changes, preserved failures and explicit timing deferral reconciled. Later added features retain their owners and are not inferred accepted by this review. |
| P16 | Independent system review complete. **Open: Duncan’s explicit project acceptance.** Source, distribution, technical review and Operator decision remain separate. |

## Current documentation finding and stopping point

I independently inspected all 14 old/new source targets. For example the 0.9.0 OrbitModes parent getter link lands on the mode-count body at modes.rs:550; the intended accessor is at 554. Two wire targets land on braces. Other targets shifted a few lines within the intended explanation. All files/lines existing did not detect this. Sophie retained MT-08 and a patch in planning, without changing the released sources. This bounded newer documentation defect does not invalidate the original migration’s correct 0.8.0 targets or the reproduced API/MIDI continuity. It does prevent a claim that all current documentation is accurate.

No technical correction to the original extraction remains requested. I recommend presenting this verdict and both project retrospectives to Duncan for his acceptance decision, with DM-05/MT-05 deferred and MT-08 plainly open. No assembly self-acceptance, source edit, commit, push, publication or next project follows from this record.
