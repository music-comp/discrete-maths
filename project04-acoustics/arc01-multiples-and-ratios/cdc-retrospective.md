# Provider Arc01 retrospective

Coordinator synthesis, 27 December 2026. Read with the [slice retrospective](slice01-multiples-and-ratios/cdc-retrospective.md) and [independent composition review](cdc-verification.md).

## What held up

The seventh term at 110 Hz gave a simple handoff test. The harder question was whether a learner could distinguish the same octave class in different registers. Giving mt-rs the integer index alongside the product and providing the exact octave reduction separately made that possible. The wider rational operation also survived negative carries, large cancellations and periods close to one. For D2, continue to separate checked numerical behaviour from musical labelling. Floating comparisons will require their own error analysis. Integer reconstruction worked here because these witnesses are rational.

## What changed

The first rehearsal used stable twice. The slice reviewer detected the duplicate compiler. The coordinator reran both release bases on 1.91.0, added an explicit selector and version check to the Rust runner, and used both compilers on the actual candidates. Sol’s independent pass and a fresh composition review confirmed the correction. Stable and MSRV produced different archive hashes despite equal extracted files. Keep the selected hash and compiler with a pinned handoff.

## Follow-through

The Project04 coordinator owns the next preflight. Reconfirm the toolchain identities and the actual provider selected by Cargo. During a separately authorised integration, preserve both sets of README examples and the combined CI test list. Re-run Project03 and acoustics against that future combined source. The scratch conflict check has no behavioural evidence about that revision. No project scope or framework change follows from a single pair.
