# D2 implementation · Signed logarithmic distances and equal divisions

## Assignment

Work on `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/feature-acoustics`, `feature/acoustics` at `a5abb6477eceb0dcd3d783e467027eeee4c62a63`. Check clean branch and pin. Read AGENTS.md, the arc, slice and project plans with ledgers, the reviewed ratio code, tests, README and CI. Scope is `src/logarithmic.rs` (or its own module directory), `src/lib.rs`, `tests/logarithmic.rs`, README and the existing CI release selection. Do not modify dependencies, lockfiles, version, planning, other worktrees or remote refs. Use direct tools and Rust for every probe. Use Rust guidelines EH-01/04, API-20 and the crate's public validation conventions.

## Binding contract

The project D2 text and DA03–05 govern. Provide `log2_ratio(x: f64, reference: f64) -> Result<f64, ...>` and a checked `EqualDivision::new(anchor: f64, period: f64, divisions: u32)` with `value(index: i32)` and `nearest(target: f64)`. Nearest exposes signed `index()`, `value()` and `log2_error()`. Keep errors typed and useful. Public API adjustments require coordinator agreement. No music, named notes or MIDI policies. Standalone base-two distance must cover **all** pairs of positive finite f64, including adjacent subnormals and extremes. Preserve sign for adjacent values and exact zero for identity.

Make the operational tie rule precise. Between distinct finite neighbour outputs lo and hi compare target² with lo × hi, exactly for the represented f64s, lower on equality. No blanket epsilon or rounded-log equality. Cover the 1/4 bracket with target 2 and next_up/down. Support the full signed register needed by finite ordinary 12-EDO targets. Return typed errors for invalid domains, indices or unrepresentable results. Document numeric limits and ambiguous/collapsed levels. No unbounded search. Exact grid hits, including extremes, must not require a representable adjacent degree solely to return the hit.

## Recommended route and tests

Represent a positive f64 as an integer significand times a power of two, normalising subnormals as needed. Products of two significands fit u128. Compare by top exponent then align only matching orders. For logarithmic residuals use ln_1p on a small relative difference, otherwise split exponents or safely subtract logs. Keep anchor precision on powers of two and at index zero, avoid an overflowing factor times a tiny anchor. Consider separating whole and fractional octaves. Compute a candidate via log distance, bracket against actual levels, and reject unresolved ordering or unsupported registers explicitly. Cross-check an independent finite search on many grids. Avoid precision loss from subtracting nearly equal logarithms. Private layout is yours. Raise concerns early.

Exercise S1–S5, including 145 between 100 and 200, 31 divisions, non-octave period, seams, extreme index limits and both sides of ties. Add runnable examples and include logarithmic tests in release CI. Run fmt, warning-denied Clippy, docs, debug/release suites on stable and 1.91.0. Commit only assigned paths and report SHA and tree immediately for independent package replay. Save your S1–S5 proposed close with commands, design limits and open items to `/private/tmp/overtones.8hLLskFt/d-cc.md`. Do not self-accept or start M2.
