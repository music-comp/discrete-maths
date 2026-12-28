# Arc02 · Find every symmetry

**[Accepted locally](closing-report.md) · 28 December 2026** · [Project05](../project-plan.md) · [Ledger](ledger.md)

Ask for every relabelling carrying C–G / D–A to C–D / G–A. A single answer misses seven choices. Even distinct maps of the three pairings lose information about individual voices. Deliver DM-07 for [TL05–07](../ledger.md) and Project11 Arc01 with a checked query on a finite action. The result must preserve acting elements and existing group order, handle disconnected orbits and invalid inputs, and preserve all prior public behaviour.

**One slice.** [Slice01](slice01-transporters/slice-plan.md) delivers the query, public examples and tests. Verify the labelled slot action and both cosets, and independently reproduce all 51,984 T/I queries from the actual catalogue using an external client of the unpacked crate. Check both compilers, legacy examples, dependencies and the provider handoff. No second group closure or music policy in the general API.

## Authority

Duncan selected Autonomous Mode through local closure of this arc on `release/0.2.x`, using the same explicit OpenAI Codex assignments. This coordinator owns the arc, first prompt, integration and records. GPT-6.1 Sol High handles slice design and independent CDC review. GPT-6 Luna High implements. A fresh GPT-6.1 Sol High context gates the assembled arc because the slice reviewer participates in closure. Use two contributors, expedited handoffs, up to five unsuccessful iterations, independent verification and CDC retrospectives at slice and arc. Escalate material changes or unresolved findings to Duncan. No model substitution.

GitHub `planning` already matched `3e8817953ec4d0e553a521a3e29be8aac6a34094`. After the requested push [CI passed on 1.91.0 and stable](https://github.com/music-comp/discrete-maths/actions/runs/52351410847) at `6c1e5e83605718e84f576be82919a5a4945eb21e`. Planning has no push trigger. Isolate records from acoustics at this planning baseline and integrate into `.worktrees/planning`. Use `.worktrees/release-0.2.x` for source. Local Arc02 commits only. No subsequent push, new release, change to mt-rs or acoustics, Arc03 start or project acceptance.

## Version history

- **1.0 · 28 December 2026** — Open the complete transporter query after the verified Arc01 push.
- **1.1 · 28 December 2026** — The [fresh gate](cdc-verification.md) accepts the assembled API at `a17134e`. The [retrospective](cdc-retrospective.md) passes the product-order control to Arc03. Scope unchanged.
