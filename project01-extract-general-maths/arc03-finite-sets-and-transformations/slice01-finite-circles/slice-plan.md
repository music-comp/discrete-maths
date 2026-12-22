# Project01 · Arc03 · slice01-finite-circles · Finite circles, actions and searches

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Assignment](cc-prompt.md)

Provider `26ec9b1324bb46d7b75e04ee8e090bcf60278e9c` and adopter `abd53eab409beec4a2286da0177a7af9ea616a05`. Read the two Arc03 plans, corresponding project delivery sections and prior closes. The musical reference is unmodified mt-rs 0.7.3 at 2439924. Read the actual source at each pin. Preserve all public mt-rs signatures, ordering, validation, Serde and musical output. A shared pair has one implementation. Sophie alone mutates the checkouts. The registry and hosted gates remain separate.

## Finite circles

Implement the reusable operations in the provider only. Inspect mt-rs set_class/mod.rs, quintal/{group,orbit,modes}.rs, chord/mod.rs and scale/mod.rs. The module should work for rhythm as well as pitch. Add a public finite module with a CyclicSet (private positive u32 period and sorted distinct Vec<u32>, derived Eq and ordering including period). Use a fallible constructor from unsigned values that reduces arbitrary inputs, sorts and deduplicates, accepts empty and rejects period zero. Keep the existing CycleError where it fits. Expose read-only points, period and modular membership. Subset tests must respect the ambient period. No dependency or unbounded allocation indexed by arbitrary periods.

Bind T(x) = x + n and I(x) = n - x, reduced modulo period. Offer translated and reflected images for signed i64 shifts including both extremes. Prefer composing existing carry with a canonical reflection. Return distinct T/I orbit images in ascending order, including one image for empty. Explicit enumeration may scale with period, document cost and avoid loops over the period for empty, prime form and single images. Return actual cyclic order minimizing (outer span, complete ascending offsets from start, starting coordinate). Prime is the lexicographically lesser zero-based normal pattern for the original and its reflection, equivalent to checking every T/I because tied starts have identical offsets. Count folded nonzero unordered pair classes once per pair, including even-period antipodes, with sparse u64 counts. Reuse existing laws. Do not impose a traditional Forte tie rule.

## Matching

Provide distinct left rotation indices for an arbitrary equality-comparable slice, first occurrence in order and empty gives no rotation. Provide a rooted step calculation for period, root and the other coordinates supplied by the caller. Reduce, take forward distances, sort, return consecutive differences from zero, retaining repeats and leaving out the closing gap. Provide a reusable translated-template search for all ascending shifts whose translated template contains a target, with the actual image or accessible via translate. Preserve symmetric equivalent roots. A mismatched period never matches. Empty target allows every shift, preferably lazy. Avoid multiplying the search by every mode where a native iterator suffices. Prefer a clear domain-neutral API, no music types. Keep template labels and stable result sorting in the adopter.

## Scope and tests

Change only provider modules, integration tests, README, NOTICE and add new tests to the release workflow's release-test command. Test periods 1, odd, even and u32::MAX where bounded, empty, duplicates, ties, antipodes, noncanonical inputs, mismatches, malformed inputs and sparse extremes. Add a full 4,096-set oracle comparing rotation offsets, prime across all actions, pair histograms and distinct images independently, plus adversarial root and template controls. Keep debug CI practical. Include discoverable docs, examples and provenance with both existing MIT notices. Do not copy code without proper attribution. Confirm cargo fmt, Clippy and docs with denied warnings, locked debug/release tests, archive and independent clients. One API implementation, no mt-rs mutation in this slice.

## Assignment history

- v1.0 · 2026-12-22. Sophie issued the initial assignment under the joint Arc03 authority.

- v1.1 · 2026-12-22. [Original](cc-prompt.md) extended during implementation by [current assignment](cc-prompt-iteration01.md). Two general subset operations also serve the OTH vertex and edge predicates. Preserve the original work. Both return together for acceptance.

- v1.2 · 2026-12-22. [Accepted locally](closing-report.md) at b6241fa and abd53ea after [independent review](cdc-verification.md).
