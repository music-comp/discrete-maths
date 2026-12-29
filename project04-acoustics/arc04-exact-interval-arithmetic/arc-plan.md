# Arc04 · Exact interval arithmetic

[Project04](../project-plan.md) · [Composition criteria](ledger.md) · [Study](../artifacts/harmonics-review/README.md)

Combine positive rational intervals and measure the directed interval between them without dropping register. A composer can build a fifth, its complementary fourth and two distinct E5s from one series. An octave remains 2/1 until explicitly reduced.

## Scope and ownership

On 29 December 2026 Duncan authorised one complete paired arc in Autonomous Mode using the previous explicit OpenAI Codex configuration. This chat coordinates and owns integration, planning commits and final acceptance. GPT-6.1 Sol High (sol04) directs the slice and independently verifies GPT-6 Luna High (luna04) as CC. A fresh GPT-6.1 Sol High reviews joint composition as required by the standing project. No substitution. Use the collaboration framework, Rust guidance and AGENTS.md. Keep all custom tools and tests in Rust. Local commits only. Stop before publication, pushes, main updates, version changes, further arcs or project closure.

[Slice01](slice01-exact-intervals/slice-plan.md) covers the small vertical change in both repos. Start with discrete-maths release/0.2.x c422800 and mt-rs release/0.9.x 13b9dbec. D1 already cross-cancels positive products. The accepted D3/M3 consumer supplies registered pitch comparisons and Project11 supplies transport. Neither needs reimplementation. Use one Project04 planning home for this cross-repository commission. Keep the closed consumer records intact.

## Verification

Use the independent widened reference in the study and exercise nontrivial factors and representability limits. Preserve the pure_fifths transcript checked by Project10. Run the new musical result against an extracted Cargo package, confirm a single provider and repeat the study, tests, lint, docs and package checks on Rust 1.91.0 and stable. See the slice records for reproduction. Maintain existing coverage and feature checks. Repeat affected checks after any repair. Resolve material changes with Duncan. Record each correction separately, with a maximum of three remediation rounds before escalation.

## Version history

- **1.0 · 29 December 2026** — Pair exact arithmetic with its two consuming demonstrations.

- **1.1 · 29 December 2026** — [Slice01](slice01-exact-intervals/closing-report.md) closed at planning `13202a7`. Existing Project10 fixtures required byte-compatible fifths output. The new two-route demonstration has its own example. The previous UAT extraction lacked the exact API, so the adoption guide now stages the reviewed archive. The scope and single-slice design were unchanged.
