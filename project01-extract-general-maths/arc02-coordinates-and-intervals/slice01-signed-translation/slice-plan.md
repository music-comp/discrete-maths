# Slice 01 · Signed translation with carry

[Arc 02](../arc-plan.md) · [Ledger](ledger.md) · [Issued assignment](cc-prompt.md)

**Issued 22 December 2026 by Sophie.** Duncan requested first-slice dispatch to CC (OpenAI GPT-6 Luna High), with CDC (OpenAI GPT-6.1 Sol High) independently reviewing. Execution ends after this slice. Sophie manages the planning index and preserves the handoffs. CDC provides the independent decision and retrospective for integration. CC owns only the provider paths below and a scoped local commit. No substitution or concurrent source writer.

## Baseline and need

Use provider `03df7dc76fb8ae556ae3cf762ad037a73bc01314` on `release/0.1.x` in `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.1.x`. The Arc 01 adopter `f2e07bba0cd460184f3bd1da4ebb594b2edda131` in `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/discrete-maths-arc01` is a read-only witness, even as Project08 prepares a separate 0.8.x worktree. Neither mt-rs checkout is an implementation target. The provider is dependency-free 0.1.0, Rust 2024, MSRV 1.91.0. Clean preflight on macOS arm64, bash, stable 1.95.0. Both Arc 01 CI jobs passed. No global Cargo configuration. Keep scratch outputs separate.

`Pitch::as_u8` reduces natural letter plus signed accidental. `note_from_spelling_and_absolute` needs divisibility and quotient together. Directed scale movement duplicates wrapping. A rhythm sequencer shifting an onset needs both its new pulse and its bar change. Existing `forward_gap` answers how far to travel to the next occurrence. It cannot recover direction or count turns from displacement. Preserve its equal-endpoints rule.

## Binding contract

Add just this operation to `music_comp_discrete_maths::cyclic`.

```rust
pub fn translate_with_carry(
    period: u32, start: u32, displacement: i64,
) -> Result<(i64, u32), CycleError>
```

For period p and canonical start s, return (q, r) satisfying **s + displacement = p × q + r** in mathematical integers with 0 ≤ r < p. The signed carry q is relative to the cycle containing the start. A zero start also decomposes any signed coordinate. Reject period zero first with ZeroPeriod, then start ≥ period with OutOfRange { index: 0, value: start }. Never reject a displacement, including i64::MIN. Constant time and space, no heap, global state, unsafe code, silent normalisation of the start or changes to old API, errors or package metadata.

**Recommended route.** Reuse private check_period and check_coordinate. Widen both addends before adding in i128 and take div_euclid and rem_euclid by the widened positive period. Narrow using checked conversions with a documented proof. For displacement d ≥ 0, 0 ≤ q ≤ d because s < p. For d < 0, d ≤ q ≤ 0. Remainder is bounded by p − 1. A quotient-first alternative with equivalent proof is fine. Never negate MIN, truncate division on negative totals, add in i64 before widening, or loop by displacement. Private mechanics and prose are CC's to choose.

## Falsifiable checks

- On period 12, (start, shift) of (11, 1), (0, −1), (4, 0), (4, −12), (2, 35) yield (1, 0), (−1, 11), (0, 4), (−1, 4), (3, 1). Compare forward_gap(12,4,4) = 12. On 16, (1, −3) gives (−1, 14). On 7, (0, −15) gives (−3, 6).
- Check periods 1, 2, 12, u32::MAX and starts 0 and p−1 with MIN, MIN+1, −1, 0, 1, MAX−1, MAX. Verify the defining equality in i128 and residue range independently of division. Include period 1 returning (d, 0), period 2 start 1 shift MAX giving (4611686018427387904, 0), invalid zero period plus invalid start and invalid start exactly p. Run debug and optimised.
- Exhaustively check p=1..16, every start and each d from −2p through 2p inclusive against a one-step signed walker tracking seam crossings. Assert 6,120 cases (4 × sum of squares through 16 + sum through 16). Check composing two representable small shifts adds carries and retains the final residue. Make an independent identity check, not a round trip alone.
- Explain bar crossings and accidental spelling in executable rustdoc and pasteable README. Show that the caller supplies the written register and spelling. Credit historical `20c9f2a:src/note/pitch.rs::into_u8` and Duncan's correction at `1923fcf8` in NOTICE, distinguishing independently derived generalisation from copied source. Keep both MIT texts. No other dependencies or versions.

## Verification and handoff

Allowed paths only: `src/cyclic.rs`, `tests/cyclic.rs`, `README.md`, `NOTICE.md` and optionally updated module overview `src/lib.rs`. Existing CI already runs the cyclic test target. Use fresh CARGO_TARGET_DIR per reviewer. Run the seven workflow commands on stable and exact 1.91.0, including all-feature tests, both named release targets, warnings-denied docs/Clippy, formatting and clean verified package. If necessary use the isolated Rustup copy at `/private/tmp/discrete-arc01.xXAbB7/rustup` only for +1.91.0 after checking versions, or recreate an isolated copy. Verify archive notice, licence, tests, public imports and Cargo metadata. Run an external client outside the worktrees from extracted source exercising both new domains, deterministic errors, the overflowing intermediate, a prior gap and a sequence example. Check the README snippets externally.

Return exact identities, intake, applied guides, tests and attempts, scope diff, archive SHA-256, downstream path, per-row outcomes, operation key CO-TRANSLATE, untouched callers and next migration owner. No new durable artifacts expected. If a failure needs a fixture, send it for the owning slice's `artifacts/` with the unmet need. Return reports to Sophie in scratch. No mt-rs edits or remote actions.

## Assignment history and readiness

Sophie reviewed the pinned APIs, error precedence, private validators, old tests, CI, pitch and written-register callers, previous notices and licence. Rust guidelines API-02 informs owned scalar results, EH-01 requires typed recoverable errors, DC-01 requires documented semantics, errors and examples. Oracle, arithmetic bounds, allowed files and delegation are resolved. Initial assignment `arc02-coordinates-and-intervals/slice01-signed-translation/cc-prompt.md`, issued 2026-12-22, no predecessor. Preserve issued text. Corrections use numbered siblings up to the project limit.

**Closed 22 December 2026.** [Accepted on initial issue](closing-report.md). Eight rows independently resolved. No later assignment issued.
