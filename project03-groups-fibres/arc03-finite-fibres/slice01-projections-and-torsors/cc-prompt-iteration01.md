# Slice01 · Correction 01 · Rust 1.91 Clippy

The exact b4723c38ff432e807f7d4057ea9490179399fb91 candidate fails S6 under 1.91.0 Clippy with warnings denied. See the [original assignment](cc-prompt.md) for unchanged scope, required reading and constraints.

In the same isolated clone change only the two test assertions at tests/fibres.rs lines 325 and 359 to `uniform_shift(x, y).is_none_or(|d| d % 12 != 0)` or a demonstrably equivalent idiom clean on both toolchains. Retain both comparisons and all assertions. Run fmt, Clippy with warnings denied, fibres tests and diff checks on both compilers. No lint suppression. Make a new commit, send its pin and append the result to the existing implementer handoff. Both package matrices and independent probes must be repeated at the final pin.
