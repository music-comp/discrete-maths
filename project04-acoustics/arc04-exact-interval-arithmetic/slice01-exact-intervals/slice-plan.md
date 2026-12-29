# Slice01 · Exact intervals

[Arc04](../arc-plan.md) · [Acceptance checks](ledger.md) · [Existing study](../../artifacts/harmonics-review/README.md)

## Goal and source contract

Expose exact composition and directed quotients of positive ratios, then use them to explain pure fifths, complementary fourths and the syntonic comma in mt-rs. Deliver an independently accepted local paired checkpoint on the existing release branches. Publication, pushes, main updates, version changes, later arcs and Project04 closure are outside this commission.

The provider baseline is discrete-maths `release/0.2.x` at `c42280073df9a77cc24447f97833bc7ef2f5597d`, in `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/release-0.2.x`. The consumer baseline is mt-rs `release/0.9.x` at `13b9dbecbbfdb3a12e9c7156bab5f1d6bb5bfd86`, in `/Users/oubiwann/lab/music-comp/mt-rs`. Source revisions and cleanliness must be revalidated at review. A declared version is not package identity.

## Authority and ownership

Duncan authorised the bounded Arc04 in Autonomous Mode with the recorded OpenAI Codex configurations. Luna (GPT-6 High) is CC; Sol (GPT-6.1 High) owns slice design and independent review. The coordinating context owns the initial implementation prompt, arc/project records, source integration, package and full toolchain matrices, planning commits, and final acceptance. Sol writes planning/review records only, with no source edits or Git mutations. The fresh composition reviewer remains a separate arc gate. Preserve useful evidence and every unresolved finding. Escalate material scope or contract changes; at most three remediation rounds before escalation.

## Implementation and preservation

1. In `src/ratio.rs`, add `PositiveRatio::checked_mul(self, other: Self) -> Result<Self, RatioError>` and `checked_div` with the same shape. Reuse the existing cross-cancellation rule; reverse the right operand internally for division. A result is positive and coprime. Return `RatioOverflow` exactly when the fully reduced numerator or denominator cannot fit `u64`, avoiding premature product overflow. Retain `reduce` and signed period counts. Keep reciprocal internal; add no arithmetic traits or general rational API.
2. Document the contract at the methods, including cancellation, directed values below one, overflow and explicit period reduction. Add regression tests that retain independent expected values. Exercise nontrivial cross factors and both numerator and denominator overflow, units, equal operands near `u64::MAX`, inverse products, both comma directions, and forty successful pure fifths followed by genuine overflow on the forty-first.
3. Adopt exact arithmetic in `crates/mt/examples/pure_fifths.rs` while preserving stdout byte for byte. Preserve its partials 1, 3, 9, 27; independent shifts 0, −1, −2, −3; ratios 1/1, 3/2, 9/4, 27/8; notes C3, G3, D4, A4; frequencies, cents and final A3/A4 explanation. The established parser is `mt-rs/.worktrees/planning/project10-harmonics/arc03-comparison-and-pure-fifths/artifacts/examples.rs`.
4. Add a separate runnable consumer such as `two_routes_to_e`. From the common fundamental C3/16, derive partial stacks 16,24,36,54 and 54,72,96,128 with steps 3/2 and 4/3, meeting at partial 54. Retain registered nearest MIDI [48,55,62,69] and [69,74,79,84], and C⟨5⟩/A⟨4⟩ meanings. Derive 4/3 = (2/1) ÷ (3/2), (3/2)(4/3) = 2/1, and six ascending steps spanning exactly three octaves. Continue a fifth to partial 81; compare partial 80, with octave ratios 81/64 and 5/4. Compute directed 81/80 and 80/81 explicitly before any display rounding. Both nearest pitches remain E5, MIDI 76, with distinct frequencies and signed residuals. This is mathematical demonstration and untimed harmony education. Keep spelling, register, OTH, MIDI and cents policy with mt-rs; no public CLI change or new transport abstraction.

## Independent verification and exit

Sol will inspect the actual diffs and existing fixtures/CI, then build a temporary Rust client against a fresh extracted local Cargo provider package. Its arithmetic oracle widens raw products to `u128`, computes their GCD, reduces, and only then narrows to `u64`; it must not reproduce the provider's cross-cancellation implementation. Use finite small-component and boundary-rich cases for product and both directed quotients, checking the complete `Result`, reduced components and unnormalised register. Check the specific musical witnesses above, legacy stdout bytes, independent frequency/cents expectations, and the distinction between quotient and period reduction. Reuse the earlier study for regression without presenting its old runs as current evidence.

Use isolated private scratch and `CARGO_TARGET_DIR`. All custom programs, probes and data generation are Rust; invoke standard tools directly. The coordinator supplies full Rust 1.91.0 and stable test/lint/docs/package/feature matrices and source/package provenance. Sol reproduces substantive arithmetic and consumer behaviour independently, checks a single extracted provider in the consumer dependency tree, and attributes coordinator-only matrix evidence. A local package override establishes local adoption only. Every S-row needs final disposition and evidence before slice close; fresh independent composition and higher-scale acceptance remain arc gates.

Durable supporting evidence belongs to this slice's `artifacts/`; temporary build/cache files stay in private scratch. The slice closes with `closing-report.md`, `cdc-verification.md`, and `cdc-retrospective.md`, followed by explicit bubble-up to A1–A3 and DA11–DA13. The coordinator owns all Git staging and commits.

## Assignment history

Current assignment: initial `cc-prompt.md`, issued by the coordinator to luna04 and independently accepted by sol04 on 29 December 2026. The original preparation wording is superseded by this close-time reconciliation; the coordinator confirmed that its earlier issuance-state patch had not applied. No issued prompt is altered.

| Date | Assignment | Predecessor | Reason | Disposition |
|---|---|---|---|---|
| 2026-12-29 | `cc-prompt.md` | none | Exact provider operations and paired musical adoption | Issued to luna04 by coordinator; returned proposed-done; accepted by sol04 (zero implementation remediation rounds) |

## Version history

- **1.0 · 29 December 2026** — Open one joint slice for exact arithmetic and consumer adoption, retaining legacy output and explicit registration.

- **1.1 · 29 December 2026** — Slice01 accepted at provider 39fe0a5 and consumer ebcfa3d; reconcile actual assignment issuance/acceptance, preserve review correction and close all five rows. No scope change.
