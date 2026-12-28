# Slice01 · Integer lifts

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Map operations obey the signed law | Exercise ranks, arity, identity, application, noncommuting products and inverse at the arriving rank against direct pointwise results. | correctness-grade | TL02 | open | | |
| S2 | Offset families respect the checked connection | Check invalid vertex, nonedge, duplicates, arity, missing directions and inconsistent reversed offsets. Include empty, isolated, disconnected and interleaved cases. | correctness-grade | TL01 | open | | |
| S3 | Walk and trace agree where both exist | Start with a global ID. Check steps, empty walk, forward and reverse, finite projection, concatenation, both triangle starts and repeated loops. | correctness-grade | TL02–03 | open | | |
| S4 | Boundary failures remain explicit | Check both i64 limits, invalid state and rank, addition, composition and negation overflow. Separate prefix coefficient overflow from trace coordinate overflow. No partial success. | correctness-grade | TL04 | open | | |
| S5 | Users can run the triangle | Build a public client and execute README code and rustdoc from the package. Confirm offsets [0,1], two laps +1 and backward return. | serious | DM-08 | open | | |
| S6 | A clean candidate passes supported gates | Run formatting, Clippy, debug, release, docs, examples and archive inspection on stable and Rust 1.91.0. Verify unchanged dependencies, existing tests and CI targets. | serious | TL15 | open | | |
