# Project01 · Extract the general mathematics of music

**Proposed completion · 29 December 2026.** Duncan’s decision remains open in P16. [Plan](project-plan.md) · [Ledger](ledger.md) · [Reproduction and results](artifacts/acceptance/README.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## What the project delivered

The same four positions, 0, 2, 7 and 9, can describe the pitch classes of C G D A or four attacks on a cycle of twelve pulses. A new standalone client reconstructed the attacks from the gaps 2, 5, 2 and 3, including both signs of wraparound. The installed mt command independently recognised D3 A3 G4 C5 as the first inversion C⟨5⟩/D. In both distributions the arithmetic is reusable while the choice of musical interpretation stays with mt-rs.

The acceptance boundary is discrete-maths **0.1.0** at `1f81cad2` and mt-rs **0.8.0** at `99dfc2d3`, against **0.7.3** at `2439924a`. Later projects were already present at publication. We also verified continuity through **0.2.0** at `8aa82260` and **0.9.0** at `f5203814`. [The source inventory](artifacts/acceptance/lineage.log) separates these changes. The published releases and subsequent project approvals do not supply Duncan’s decision here.

## Scope and ownership

Counts below use each arc’s original operation key and entry-site definition. A function may consume several laws. A later arc may apply an earlier law to new callers. [The independent inventory](cdc-verification.md) reconciles reusable destinations. The rows are traceable to their symbol and site records.

| Original register | Extracted or adopted | Delegated | Retained by mt-rs |
|---|---|---|---|
| [Cycles](arc01-cyclic-structure/closing-report.md) | 3 families, 4 APIs, 5 sites | 1 rotation | Spelling and interpretation remain within their callers |
| [Coordinates](arc02-coordinates-and-intervals/closing-report.md) | 3 keys, 28 sites in 24 functions | 2 groups including ordinary residue and ordering | 3 groups covering register, interval convention and placement |
| [Sets and transformations](arc03-finite-sets-and-transformations/closing-report.md) | 17 keys, 32 sites | 5 keys, 12 sites | 10 groups, 22 sites |
| [Ordered stacks](arc04-ordered-stacks-and-voicings/closing-report.md) | 8 keys, 22 sites | 2 keys, 8 sites | 8 groups, 28 sites |
| [Graph relationships](arc05-graphs-of-musical-relationships/slice02-graph-adoption/closing-report.md) | 11 compositions, 13 sites | 5 keys, 7 sites | 6 policies, 13 sites |
| [Assignment and paths](arc06-assignment-and-optimal-paths/slice02-optimisation-adoption/closing-report.md) | 4 laws, 7 sites | 1 key, 1 site | 8 groups, 10 sites |

The independent count identifies 46 distinct provider operations and queries under the six original arcs, including delegated graph queries and finite equality. Four general laws at eleven sites have direct inherited witnesses. The central distinction is between a law and its uses. The exclusive prefix operation supports both scales and spelling. A directed distance is reused for interval inversion and ordered traversal. An equal endpoint is a complete turn for a positive gap and zero for a directed residue. Music retains the special octave inversion 12 → 12. Petgraph supplies graph primitives. Checked multiplicities, complete tied path ordering and centrality accounting still require explicit composition. The consumer keeps physical admissibility, name choice, artistic ranking and MIDI encoding.

Historical chord differences and scale prefixes feed Arc01. Arc02 identifies nine direct inherited adoption sites, both delegation groups and two retained policies with inherited witnesses. The later rotation record revisits existing sites. [Historical mapping and licences](artifacts/acceptance/README.md) account for all 65 original Rust paths. There is no unassigned live calculation in the agreed inventory. Duncan explicitly deferred the two deleted timing methods to [Project06 · Rhythm and Musical Time](backlog.md#dm-05--historical-rhythm-calculations). Reconsider them there when its timing contract is defined.

## Evidence and limitations

- [Arc07](arc07-full-fixes-pass/closing-report.md) repaired the CLI duplication, packaging isolation and guide issues, and explained the coverage discrepancy. The [backlog](backlog.md) records branch checks, registry delivery and the disposition of later requests. [Arc08](arc08-release-documentation/closing-report.md) owns the later reader work.
- [The paired review](artifacts/acceptance/README.md) replaces staged-only evidence with checks of six actual archives, two registry installations, both compiler matrices and eight successful push workflows. The initial 1.91 formatting and lint invocations needed missing components. Both providers passed after an isolated toolchain retry.
- The coordinator used Rust equivalents for the legacy orbit and rendering steps and preserved the original inputs, probes and strict MIDI reader. [One correction](artifacts/acceptance/cc-prompt-iteration01.md) expanded the first handoff. The final public comparison includes the complete finite domains specified in P11. The original score matches 49 musical rows, 52 attacks and all 698 bytes after 9,600 transport checks.
- The original 0.8.0 documentation route passes. The subsequent 0.9.0 field manual has 14 shifted source targets. The [MT-08 proposal](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/artifacts/acceptance/README.md#guide-targets) restores them in scratch. This separate documentation task remains open. No source was changed in either release checkout.

## Decision requested

Accept Project01 together with mt-rs Project08 on the original migration boundary, retaining the explicit Project06 handoff and MT-08 follow-up. This review makes no claim that every future generalisation has been exhausted. It starts no new project and grants no release authority.
