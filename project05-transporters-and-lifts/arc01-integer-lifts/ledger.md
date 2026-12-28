# Arc01 · Composition ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | The slice has a verified decision | Review every slice row, its correction history, independent evidence and acceptance on the final source. | serious | Slice01 | done | [Independent review](cdc-verification.md) | [Slice01](slice01-integer-lifts/closing-report.md) accounts for S1–S6. |
| A2 | Finite and integer transport agree under projection | Compare all ranks and offsets of forward, reverse and repeated paths with physical movement. Check interleaved IDs, composition order and bounded failures. | correctness-grade | TL01–04 | done | [Independent review](cdc-verification.md) | [Physical playback](artifacts/main.rs) verifies all 9,600 directed voicings and all eight starts. |
| A3 | A rank can return an octave higher | Run the two-rank triangle in the packaged README and reproduce the registered four-lap return and its reversal in an external client. | correctness-grade | DM-08 | done | [Independent review](cdc-verification.md) | [Two laps](artifacts/README.md) and the four-lap score distinguish the register. Reversal restores each state. |
| A4 | The distribution is usable | Check both compiler matrices, docs and examples, clean package and external consumers on the reviewed pin. Confirm the graph backend and dependency boundary. | serious | TL15 | done | [Independent review](cdc-verification.md) | [Package checks](slice01-integer-lifts/artifacts/README.md) include stable, MSRV and the mt-rs control. |
| A5 | The roadmap remains intact | Reconcile findings, record the provider handoff and leave the comparison, search, witness and D3 decisions visible. | serious | TL16 | done | [Independent review](cdc-verification.md) | [Handoff](closing-report.md#bubble-up-to-project05) retains all later gates. |

[Closing report](closing-report.md) · [Retrospective](cdc-retrospective.md) · Source `6c1e5e83605718e84f576be82919a5a4945eb21e`.
