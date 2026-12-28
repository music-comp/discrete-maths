# The Discrete Mathematics of Music

**[Project05 · Transporters and integer lifts](project05-transporters-and-lifts/project-plan.md)** · [Acceptance ledger](project05-transporters-and-lifts/ledger.md) · [Requests from mt-rs Project11](project01-extract-general-maths/backlog.md#next-project--musical-transport) · [Rust catalogue check](artifacts/check-musical-transport.rs) · [Arc01 · Integer lifts, pushed](project05-transporters-and-lifts/arc01-integer-lifts/closing-report.md) · [One Floor Higher](project05-transporters-and-lifts/arc01-integer-lifts/artifacts/README.md) · [Arc02 · Transporters, accepted locally](project05-transporters-and-lifts/arc02-transporters/closing-report.md) · [Eight Ways Across](project05-transporters-and-lifts/arc02-transporters/artifacts/README.md)

**[Project03 · Groups, fibres and generalised transposition](project03-groups-fibres/project-plan.md)** · [Acceptance ledger](project03-groups-fibres/ledger.md) · [Arc01 · Finite groups, pushed](project03-groups-fibres/arc01-finite-groups/closing-report.md) · [Arc02 · Generalised transposition, pushed](project03-groups-fibres/arc02-generalised-transposition/closing-report.md) · [Arc03 · Finite fibres, pushed](project03-groups-fibres/arc03-finite-fibres/closing-report.md) · [Arc04 · Edge transport, pushed](project03-groups-fibres/arc04-edge-transport/closing-report.md) · [Arc05 · Cycles and holonomy, pushed](project03-groups-fibres/arc05-cycles-and-holonomy/closing-report.md) · [Arc06 · Lifted search, pushed](project03-groups-fibres/arc06-lifted-search/closing-report.md) · [Project accepted · 28 December 2026](project03-groups-fibres/closing-report.md) · [Confluence](project03-groups-fibres/artifacts/acceptance/confluence.md)

How can two groups of players reach the same chord with different bass notes? Take the two routes through [*Four Returns*](artifacts/four-returns/README.md) and compare what each voice does.

**[Project02 · Extract the remaining mathematics](project02-remaining-maths/project-plan.md)** · [Arc01 · Dyad compatibility, pushed](project02-remaining-maths/arc01-dyad-compatibility/closing-report.md) · [Arc02 · Held dyad paths, pushed](project02-remaining-maths/arc02-held-dyad-paths/closing-report.md) · [Arc03 · Dyadic reading frames, pushed](project02-remaining-maths/arc03-dyadic-reading-frames/closing-report.md) · [Arc04 · Finite actions, pushed](project02-remaining-maths/arc04-finite-actions/closing-report.md) · [Arc05 · Traversals and register, pushed](project02-remaining-maths/arc05-traversals-and-register/closing-report.md) · [Arc06 · Constrained choice, pushed](project02-remaining-maths/arc06-constrained-choice-and-inventory/closing-report.md) · [Project accepted · 26 December 2026](project02-remaining-maths/closing-report.md) · [Ledger](project02-remaining-maths/ledger.md)

**[Paired fixes completed locally](project01-extract-general-maths/arc07-full-fixes-pass/closing-report.md)** · [Open checks and release decisions](project01-extract-general-maths/backlog.md)

The six extraction arcs and the full fixes pass are complete. [Project01 · Arc06 · Assignment and optimal paths](project01-extract-general-maths/arc06-assignment-and-optimal-paths/closing-report.md). See the Project01 records for its acceptance status. The library shipped as [0.1.0](https://crates.io/crates/music-comp-discrete-maths/0.1.0).

This is the independent `planning` branch of [music-comp/discrete-maths](https://github.com/music-comp/discrete-maths). Its first collection is [**The Algebra and Geometry of Harmony**](artifacts/README.md), including the original woodwind miniature [*Four Returns*](artifacts/four-returns/Four-returns.mid).

## Project plans

[Project 01 · Extract the general mathematics of music](project01-extract-general-maths/project-plan.md) records the extraction of a standalone Rust library and its adoption in mt-rs, including the inherited code. [Arc 01](project01-extract-general-maths/arc01-cyclic-structure/arc-plan.md) begins with the different ways a sequence of notes or pulses can describe a circle.

## Where the records live

The standard linked worktree is `.worktrees/planning` in the source clone. The planning branch has its own root commit. Keep its history separate from the implementation branch. On 21 December 2026 Duncan selected the worktree's top-level `artifacts/` for this preliminary research spanning several future projects. The path from the source checkout is `.worktrees/planning/artifacts/`.

Future formal plans follow the collaboration framework's `projectNN-<slug>/` layout at the worktree root. Work specific to an individual slice belongs in that slice's `artifacts/` by default. The present collection predates project numbering. Its [research direction](artifacts/06-library-direction.md) records goals and suggestions without opening a project or authorising implementation.
