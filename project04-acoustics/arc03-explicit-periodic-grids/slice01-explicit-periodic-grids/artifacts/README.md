# Periodic-grid verification

Use the [package runner](../../../arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/README.md) on a detached checkout of the provider commit in the [report](../closing-report.md). Use a separate Cargo home with cached registry index and archives, no configuration or credentials. Select `RUSTUP_TOOLCHAIN=stable` or `RUSTUP_TOOLCHAIN=1.91.0` explicitly. Run from this directory, substituting absolute paths.

```text
BUILD/debug/replay OUTPUT provider CHECKOUT d-proof.rs
BUILD/debug/replay SECOND_OUTPUT provider CHECKOUT d-probe.rs
```

The [coordinator check](d-proof.rs) ranks every candidate in a bounded set by absolute log distance. It skips representationally ambiguous comparisons and tests exact ties independently on powers of two. At 161 scales and seven internal or cross-period boundaries it checks the exact midpoint and both immediate floating-point neighbours. [Sol’s independent client](d-probe.rs) also carries forward public checks from earlier increments.

## A very small period repeated many times

With anchor 1, period 1 + 10⁻⁹, one degree and index −2,147,483,648, an early implementation returned 0.11677762334832388. Direct exponentiation and equal division gave 0.11677762139276725. The difference amounts to about 17 steps of that grid. Repeated squaring amplified small rounding errors. The candidate now evaluates normal powers directly, preserving a separate scaled path for otherwise unrepresentable intermediates. Both signed endpoints, the adjacent excluded indices and ±1,000,000,000 are checked.

## DM-09 · shared register arithmetic

At `6c1e5e83605718e84f576be82919a5a4945eb21e`, `src/traversal/transposition.rs` defines `PeriodicScale::rank` and `map_validated`. An exact integer coordinate first needs a membership test and an origin-relative rank. The mapping uses an i128 intermediate and returns an i64 coordinate plus the **change** in ambient period. Moving from period −1 to period 0 gives carry +1.

Here `src/logarithmic.rs` defines `PeriodicGrid::decompose` and `nearest`. The input to decomposition is already an absolute signed rank. At rank −1 in a two-degree table, Euclidean division gives period −1 and degree 1. The API returns this **absolute** period, the target level and its signed error. Virtual neighbours use wider indices to reject out-of-domain results before narrowing. No starting voice or user-selected origin enters the operation.

Both sites use Rust’s `div_euclid` and `rem_euclid`. For four degrees the pairs at −4, −1, 0, 3 and 4 are (−1,0), (−1,3), (0,0), (0,3), (1,0). A new checked primitive would have to conflate different origin, range, membership and carry rules. Project04’s disposition is a justified no-op. Preserve these two callers for Project05’s TL14 review. No transport source or planning record was changed here.

## Package provenance

To reproduce the independent source comparison, build [the package audit](package-audit.rs) in scratch. Supply absolute paths to the clean candidate checkout and both unpacked packages.

```text
rustc --edition 2021 package-audit.rs -o BUILD/package-audit
BUILD/package-audit CHECKOUT STABLE_PACKAGE "" FLOOR_PACKAGE
```
