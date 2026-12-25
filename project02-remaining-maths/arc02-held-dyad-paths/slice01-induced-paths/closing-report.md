# Slice01 · Induced graphs and separating vertices

[Plan](slice-plan.md) · [Ledger](ledger.md) · [Verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

**Delivered locally.** Luna implemented the two candidates in isolation. Sol reviewed them independently. The coordinator verified and integrated the exact commits, discrete-maths d289b5e39af572d84fdafc9ba6f81d337f7ff028 and mt-rs a14d71d15e627f5c074773c4616fb349b5ec3640. The assigned slice has four rows and all four were accepted.

## Row walk

* DS01. Stable ascending parent identities, reversible compact indices and mapped shortest paths passed 33,867 induced selections including empty selections, duplicates and isolates.
* DS02. Independent deletion reachability checked 26,705 parent and 251,085 induced endpoint queries. When a longer bypass exists the result excludes the shortest-only vertex.
* DS03. The code reuses petgraph CSR. One A* witness bounds the candidates. NodeFiltered and has_path_connecting test each candidate over the remaining graph. A compact row map preserves public indices. No graph search was reimplemented in production.
* DS04. The public example, denied-warning documentation, native checks, optimised tests, packaging, real caller and independent clients passed. See [results](artifacts/results.md) and [replay](artifacts/README.md).

## Scope and findings

The [assignment](cc-prompt.md) was read before production edits. Paired CC intake and proposal are in mt-rs Project09 at the matching slice under artifacts/implementation.md. Early build corrections concerned CSR index types, a temporary borrow, lint and standalone edition selection. They required no design change. A development-only export keeps client selection independent of profile artefacts.

## Bubble-up

All four rows delivered. No item moved or dropped. Keep the longer bypass as a regression alongside the C–G separator. The CLI and ranked Arc01 results are unchanged. Registry publication remains a separate prerequisite. This slice establishes pitch-class connectivity only. Temporal interpretation remains with Arc03.
