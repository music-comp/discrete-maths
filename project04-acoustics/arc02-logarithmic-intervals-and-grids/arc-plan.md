# Arc02 · Logarithmic intervals and equal divisions

[Project](../project-plan.md) · [Composition ledger](ledger.md) · [Slice01](slice01-logarithmic-intervals-and-grids/slice-plan.md)

At 145 Hz on a grid with neighbours 100 and 200 the nearer pitch in logarithmic distance is 200. The generic operation must answer this without knowing about notes or units. D2 implements DA03–05 and supplies evidence for DA07–09. A single provider slice delivers signed distance, a checked equal-division grid, and the chosen index, value and signed log₂ error together. No unequal grids until D3. Keep Arc01 ratios available independently.

The boundary is the geometric mean of adjacent represented positive levels. Compare x² and lo × hi as scaled integer products, preferring lo on exact equality. Do not compare rounded differences with a tolerance. If representation loses the distinction between levels or the requested registered degree cannot be represented, expose the numerical limit explicitly. Validate exact hits, adjacent floats and signed indices. Public witnesses must include irrational spacings and extreme finite values.

## Scope and ownership

Duncan requested the same OpenAI Codex Autonomous Mode configuration for both complete Arc02s. The coordinating chat owns both plans, first handoffs, cross-project decisions, evidence, local commits and acceptance within this endpoint. OpenAI GPT-6.1 Sol High (`sol02`) directs the slices and independently verifies Luna's changes. OpenAI GPT-6 Luna High (`luna02`) implements only assigned source paths. A fresh GPT-6.1 Sol High reviewer (`pair02`) tests the composed packages independently of the slice decisions, as in Arc01. No substitutions. Preserve each assignment, correction, reviewer verdict and retrospective. Escalate material scope changes, ambiguity or five unsuccessful corrections. Respect AGENTS and Rust guidelines. All custom tests, scripts, probes and replay tools are Rust.

The GitHub step covered the preceding Arc01 tips plus feature CI setup. The planning branches have no workflows. The feature CI runs test and coverage jobs without releasing. The operator’s Mac queue exception is recorded below. Use `/Users/oubiwann/lab/music-comp/{discrete-maths,mt-rs}/.worktrees/planning` for the separate planning histories, stage only Project04 and Project10 respectively, and leave other projects and release checkouts alone. No further push, merge, tagging or publication. Stop after both Arc02s close locally. D3, M3, the harmonics checkpoint and project acceptance remain open. Project04 is a continuing project.

## Verification

Pin the clean source commit, tree, parent and selected provider archive SHA-256. Reuse the reviewed Rust runner at `project04-acoustics/arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/` on explicit stable 1.101.0 and 1.91.0. Test debug/release, examples, packaging, warning-denied docs and Clippy. Use the stable provider extraction for **both** consumer runs. Confirm Cargo metadata and trees for the staged workspace and installed command. Use fresh package clients and independent numerical witnesses. Compare earlier CLI fixtures allowing only intentional help additions. Test optional features separately and measure stable workspace coverage with cargo-llvm-cov 0.9.4 at the 90% mt-rs gate. Reconcile all ledger rows before local acceptance.

## Hosted baseline

GitHub planning tips were `be9ee6f` and `2258d9d` respectively. [Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52332336715) on `feature/acoustics` at `a5abb6477eceb0dcd3d783e467027eeee4c62a63` and [consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52334623385) on `feature/harmonics` at `bac52872b37f3b979823e1c5de3a61592412b0d3` are the baseline runs. The provider passed. Consumer lint, coverage, Linux, MSRV and Windows passed. GitHub did not allocate the original Intel runner. With the replacement Mac job queued, Duncan explicitly authorised local Arc02 work while the coordinator pursues hosted CI. Record the final status at close. Those runs cover the pushed Arc01 branch tips and workflow setup only. The first consumer run on `87354bf` encountered a stalled Intel queue. The feature-only fallback runs the original tests for both Apple Silicon and x86-64 on macOS 26. Release settings remain unchanged. Consumer feature CI uses a workspace-only patch pinned to the reviewed provider commit and refreshes only the temporary lockfile. For a future authorised push, send the new provider revision before the dependent consumer. No registry release or change to Project03 is implied.

## Version History

- 28 December 2026 · Open D2, gate adoption on the reviewed archive and close on the composed consumer.
- 28 December 2026 · [Accepted slice01-logarithmic-intervals-and-grids](slice01-logarithmic-intervals-and-grids/closing-report.md) at `a9aa431`.
- 28 December 2026 · [Local close](closing-report.md) at `a9aa431` after paired composition.
