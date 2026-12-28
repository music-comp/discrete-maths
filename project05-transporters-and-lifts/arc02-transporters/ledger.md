# Arc02 · Composition ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | The only slice is independently accepted | Check every slice decision, assignment and correction against the candidate. | serious | Slice01 | done | [Independent review](cdc-verification.md) | [Slice01](slice01-transporters/closing-report.md) closes all six rows. |
| A2 | The acting group survives projection | Use an external client to verify all nine pairings, both cosets and the retained relabellings, plus unreachable and invalid inputs. | correctness-grade | TL05–06 | done | [Independent review](cdc-verification.md) | [Small actions](slice01-transporters/artifacts/oracle.rs) and all eight [variations](artifacts/README.md). |
| A3 | All musical relations are complete | Compare 51,984 exact witness lists to independent T/I arithmetic including the opening and its traversal. | correctness-grade | TL07 | done | [Independent review](cdc-verification.md) | [Direct arithmetic](slice01-transporters/artifacts/eight.rs) recovers the distribution, T₀ and I₉. |
| A4 | Distribution preserves prior capabilities | Verify both toolchains, archives, README and downstream use including registered returns. | serious | TL15 | done | [Independent review](cdc-verification.md) | [Both distributions](slice01-transporters/artifacts/README.md) and preserved consumers. |
| A5 | Consumer and scope are reconciled | Record DM-07 disposition, Project11 mapping, costs, limits, later gates and any omissions. | serious | TL16 | done | [Independent review](cdc-verification.md) | [Project11 handoff](closing-report.md#provider-handoff) and later checks retained. |

[Closing report](closing-report.md) · [Retrospective](cdc-retrospective.md) · Source `a17134e00fb9541e9b764e50a967cb34a250bb87`.
