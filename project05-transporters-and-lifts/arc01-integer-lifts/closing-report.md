# Arc01 · Carry the missing octave

**Accepted locally · 28 December 2026** · [Ledger](ledger.md) · [Verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Listen to One Floor Higher](artifacts/One-Floor-Higher.mid)

At `6c1e5e83605718e84f576be82919a5a4945eb21e` on `release/0.2.x` a client can carry an integer with each finite state. In the [duet](artifacts/README.md), the players can come back to their own parts with the opening fifth an octave higher. A finite permutation alone cannot distinguish this from staying put.

## Composition

- **A1.** [Slice01](slice01-integer-lifts/closing-report.md) was the only planned slice. It delivered the public API, tests, documentation and CI target together. All six rows have a [separate CDC decision](slice01-integer-lifts/cdc-verification.md). No slice was added, deferred or dropped.
- **A2.** The [external client](artifacts/main.rs) builds the directed maps from the original seeds using sorted, interleaved global IDs. It reconstructs physical semitone moves on 9,600 directed voicings. The 290 directed edges with rank-dependent carries show why one integer per edge would fail for these representatives. The [independent route check](artifacts/route.rs) also matched 1,152 physical movements from three registers. All eight full traces agree with finite projection and literal stepwise movement. Reverse order restores the complete traces. Sol’s smaller cases independently exercise noncommuting actions and arithmetic failure.
- **A3.** In the packaged README, a closing swap carries [0,1] and its reverse carries [−1,0]. Two laps return each rank with +1. At the larger scale, four laps reproduce the 49 scored states of [Four Returns](../../artifacts/four-returns/README.md), from [48,55,62,69] to [60,67,74,81]. Zero laps and four laps both give the identity on eight ranks. Only four laps carry +1 on every rank.
- **A4.** The [matrix and distribution record](slice01-integer-lifts/artifacts/README.md) gives both compiler runs, archive hashes, the downstream control and replay instructions. The only dependency remains petgraph. Integer offsets reuse the finite graph, projection, permutations and directed edge validation. The five changed files add the module and exports, tests, CI target and README example. Existing examples and all previous targets remain.
- **A5.** The handoff below preserves the project boundaries. [Arc plan history](arc-plan.md#version-history) records the opening and local decision. No changes to the promised capability or sequence.

## Bubble-up to Project05

**Provider handoff for mt-rs Project11 Arc04.** Use `transport::{IntegerMap, IntegerConnection, IntegerLiftError}` at the pin above. Give `IntegerConnection::new` a borrowed `Connection` and one `(from, to, Vec<i64>)` for each direction, indexed by ascending global state IDs within the source fibre. `walk` returns a map on local ranks. `step` and `trace` operate on global IDs paired with the actual integer. A trace includes its initial pair. The consumer chooses representatives, octaves, instrument ranges and spelling. An i64 failure concerns arithmetic, independent of any performer's range.

The distinction between a prefix displacement and an actual coordinate matters for later search. A summary can be representable where playback fails and the converse can occur. Arc03 should use the checked step on the selected state. Do not discard a valid state on account of some other rank. No extra slice or project change is needed.

**Scope reconciliation.** Nothing promised for Arc01 is missing. TL01–04 have local evidence. All [project criteria](../ledger.md) stay open for the final combined pin. DM-08 continues in Arc03 with representative changes, comparison and bounded search. Arc02 owns DM-07, the complete finite transporter query. DM-09 stays with the Project04 D3 review and TL14. Recheck combined acoustics and transport before the 0.2.0 API handoff. No consumer adoption, release push, hosted CI claim, publication or project acceptance follows from this local decision.
