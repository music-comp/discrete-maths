# Arc02 · Coordinating retrospective

## Did the abstraction help the music?

Yes, in a specific sense. A composer can supply two registered origins and one signed offset, then ask where each player goes. [Two Ways Home](slice01-aligned-scales/artifacts/README.md) uses the very same API to reverse a correspondence exactly or to advance a voicing on each return. Both use offset zero. Giving the target a different origin selects a different map. Consistently reindexing an intermediate collection while compensating the offsets leaves a composition unchanged. That distinction will matter when we introduce gauge transformations. The example demonstrates endpoints and provides a listening comparison. The MIDI checks establish notes and timing, with no claim about perception or instrumental realism.

## What worked and what needed correction

The [slice review](slice01-aligned-scales/cdc-verification.md) and [retrospective](slice01-aligned-scales/cdc-retrospective.md) document the arithmetic and sparse-domain check. The initial walking oracle could have needed billions of empty coordinate advances on a wide sparse period. We caught that before execution. Walking every coordinate suits the small cases, while checking a short tail by inspecting occupied residues covers the extreme ones. The implementation retained one direct calculation. The [period-eight probe](slice01-aligned-scales/artifacts/arc-probe.rs) also exercised two alignments on repeated, unsorted and negative inputs, conditions the four-player example alone would miss.

The Arc01 recommendation to ask Cargo to resolve packaged README dependencies worked on both compilers. A separate manual link of the reviewer’s probe on stable exposed the same directory-layout assumption again. The reviewer switched to Cargo, which I also used to run both independent probes against the unpacked distributions. Future assignments should start all external binaries there. Signed offsets composed across one intermediate origin in 441 pairs of tests. At the next relevant integration gate, the coordinator should keep the source and target anchors explicit and test mismatched as well as matching return alignments.

This review inspected the production diff, the emitted MIDI checks and the recorded Rust clients and reproduced the packaged runs at e1fee0f. It assesses the musical contract and local test approach. It offers no comparison of model efficiency and changes no work beyond Arc02.
