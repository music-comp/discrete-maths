# Project01 Arc05 Slice01 · Evidence ledger

Issued v1.0, 24 December 2026. All rows open; CC claims are proposed-done until independent CDC review of actual pins.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | Backend-independent complete indexed graph over petgraph 0.8.3, sole canonical CSR, unique edges and all positions retained | Dependency/normal tree, source call paths, borrowed sorted neighbors, duplicate/reversal/isolate and validation-precedence tests, predicate order | serious | P01 Arc05 A01-A02 | open | | |
| S02 | Petgraph distances and DAG-backed ordered paths/counts/passing points preserve the full contract | Exhaustive n<=5 graphs/all pairs; independent distance and path oracle; BFS-vs-index-order counterexample; disconnected/singleton/invalid tests | serious | P01 Arc05 A03-A04 | open | | |
| S03 | Exact checked counting and normalized endpoint-excluding Brandes; no enumeration in count/score paths | 65-layer overflow discriminates query families; independent rational small-graph scores; legacy arithmetic order; n<3/disconnected controls | serious | P01 Arc05 A04-A05 | open | | |
| S04 | Ordered petgraph edge and two-step-walk compositions plus usable documentation and preserved provenance | Arc multiplicity and ordering oracle; nonmusical README/client; original/current history witnesses and packaged notices | serious | P01 Arc05 A01,A05-A06 | open | | |
| S05 | Standalone native and extracted provider gates independently reproduced on stable and 1.91.0 | Locked fmt/Clippy/tests/doctests/docs/release graph tests/package/archive inspections and external client; exact candidate pin | serious | P01 Arc05 A01,A06 | open | | |
