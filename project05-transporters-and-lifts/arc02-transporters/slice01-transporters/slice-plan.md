# Slice01 · Return the complete transporter

[Assignment](cc-prompt.md) · [Ledger](ledger.md) · [Arc plan](../arc-plan.md)

The checked action already stores aligned arrays of group elements and their induced maps. A public scan via `group().elements()`, `induced` and `apply` can recover matches, but target validity must be checked separately and every induced lookup goes through the group index. Expose the smaller operation directly. Validate both points immediately, then borrow matches in the stored order with constant auxiliary space. Preserve the original single witness and stabiliser contracts. Distinct acting elements count separately.

Use rightmost-first composition. For any witness w the answer as a set is both `w Stab(x)` and `Stab(y) w`. The enumeration order is the group’s order. A non-normal stabiliser makes the wrong choice of side detectable. Keep the public example short and the full catalogue verification executable.

Luna owns the implementation and tests. Sol separately checks the public package. The coordinator runs the compiler and musical checks. Keep supporting evidence under [artifacts](artifacts/README.md) and later transport operations outside this slice.

## Assignment readiness

Checked the clean `6c1e5e8` source, `FiniteAction` in src/group.rs, tests/groups.rs, the README dyads, the existing `groups` CI target, `Torsor::relative` and examples/four_returns/catalogue.rs as first-witness clients. Reproduce the latter through the old package example. Sol concurs with the shared scan. Rust guidelines 02–04 and 13 support a borrowed iterator, eager typed `GroupError`, no cloning of permutations and runnable examples. The [recipe](cc-prompt.md#recipe) and [ledger](ledger.md) set public behaviour and exact test populations. No held decision. Require reviewed local integration on release/0.2.x and fresh arc review before closure.

**Accepted locally on 28 December 2026** at `a17134e`. [Closing report](closing-report.md) · [Verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md). The [original prompt](cc-prompt.md) was the only assignment.
