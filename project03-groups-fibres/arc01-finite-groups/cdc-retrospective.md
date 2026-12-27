# Arc01 · CDC retrospective

The coordinating context reviewed the [slice retrospective](slice01-actions/cdc-retrospective.md), the five changed source paths and the Rust verification clients. The goal was a composer’s symmetry query that survives packaging. The original lookup table accepted images supplied by callers. The new group API can check the action producing those images, including the case where several elements induce one map.

## What the music tested

The T/I action on 228 legal sets separates all 24 transformations. A test suite confined to that catalogue could lose the identity of acting elements without noticing. On the three dyad partitions, the same number of source elements in S₄ gives just six distinct maps. The I₉ example connects these two carriers by reversing the slots of the C stack. The [composition client](slice01-actions/artifacts/catalogue.rs) independently represents each partition by the partner of slot zero and checks the full dihedral stabiliser. The [slice reviewer](slice01-actions/cdc-verification.md) separately tested homomorphism rejection with raw vectors and noncommuting elements. These checks exercise different failure modes.

## Method and follow-through

I initially relied on a conventional Cargo output path when testing the unpacked README. Stable 1.101.0 put dependencies elsewhere. The resulting missing-crate errors affected 18 examples, including established ones. I moved the README check into a Cargo client and repeated the complete run with both toolchains. All 19 examples passed on each. This adopts the slice reviewer’s recommendation in the [retained runner](slice01-actions/artifacts/matrix.rs). Use Cargo to resolve paths at the next documentation gate. The runner's package name and version are pinned to this arc.

Independent checking duplicated parts of the compiler matrix. The distinctive evidence is the extra negative cases, package consumer and real mt-rs comparison. No timing comparison supports a claim about contributor efficiency. For future arcs the coordinator should identify which new user-facing composition needs independent reproduction and carry forward exact source pins for unchanged checks. Retain the noncommuting example when testing path order. Before an action on a larger domain, the designer should account for the number of stored maps and pairwise checks. This is a design consideration for later use, with no current defect or change to the roadmap.

The fresh arc check changed both the group generators and the representation of a pairing. Its initial summary counted every query as a returned witness, although the assertions correctly treated unreachable pairs separately. I kept the [probe](slice01-actions/artifacts/arc-probe.rs) with a separate success counter. Both compilers reproduced 4,392 returned transformations out of 51,984 queries. Future reachability reports should distinguish queries, successful results and actual applications.
