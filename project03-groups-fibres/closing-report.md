# Project03 · Groups, fibres and generalised transposition

**Project03 accepted and closed on 28 December 2026.**

[Project plan](project-plan.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Independent review](artifacts/acceptance/independent-review.md) · [Replay guide](artifacts/acceptance/README.md) · [Retrospective](cdc-retrospective.md)

## Accepted candidate

Duncan accepted the work on `release/0.2.x` at `9c5ac78a19640b1cc5a3d558245a2349b178c81c`. All fifteen technical criteria passed on the assembled candidate. The [GitHub run](https://github.com/music-comp/discrete-maths/actions/runs/52160392400) passed on stable and Rust 1.91.0. GitHub held planning `7672de11def486227e39cec042c47ea9e92e08f4` at preflight. Its push has no configured workflow. The planning branch preserves the subsequent technical review and formal decision.

## The musical test

Give four players C3 G3 D4 A4. After six changes in opposite directions around the same circuit, they land on **C3 A♭3 F4 B4** and **B2 F3 C4 A♭4**. Apply one upward step in the destination’s four-note scale to each voice of the second voicing. The result is the first voicing, in the right octave for every voice.

The [fresh package client](artifacts/acceptance/composition.rs) finds the opening by an actual group action, selects the voicing and uses its scalar successor as the search goal. A full circuit moves each family forward one place under common-tone transport. Holding the indices fixed instead gives only the identity. These statements depend on the chosen transport and the selected states. They make no general claim about hearing a tonic.

The destination D3 A3 G4 C5 needs at least 2 + 2 + 5 + 3 single-semitone moves. Search attains twelve. [Counting](arc06-lifted-search/slice02-four-returns/artifacts/README.md) finds 30,988 shortest ascents. To recover this particular music we take the twelve base destinations from the first lap of *Four Returns*, lift them four times without resetting the players, and compare every row. The bass visits C3 D3 G3 A3 C4. The final stack is C4 G4 D5 A5. The finite rank has come home while the players have risen an octave.

The new [Confluence](artifacts/acceptance/confluence.mid) asks what happens when the two dual families start an octave apart at their closest voices and follow opposite directions. The closing D4 is the only unison across the two quartets. The [listening guide and player instructions](artifacts/acceptance/confluence.md) identify who moves and when. The study is supplementary. Duncan’s original musical question and the preserved four-part piece remain credited in the [score](../artifacts/four-returns/README.md).

## How the evidence fits together

| Arc and evidence | Source | Contribution | Listening route |
|---|---|---|---|
| [Arc01](arc01-finite-groups/closing-report.md) · [ledger](arc01-finite-groups/ledger.md) · [review](arc01-finite-groups/cdc-verification.md) | `0a452fe` | Finite actions distinguish the pairing stabiliser from the kernel. | [Four Returns](../artifacts/four-returns/Four-returns.mid) |
| [Arc02](arc02-generalised-transposition/closing-report.md) · [ledger](arc02-generalised-transposition/ledger.md) · [review](arc02-generalised-transposition/cdc-verification.md) | `e1fee0f` | Signed scalar steps keep track of periods. | [Two Ways Home](arc02-generalised-transposition/slice01-aligned-scales/artifacts/two-ways-home.mid) |
| [Arc03](arc03-finite-fibres/closing-report.md) · [ledger](arc03-finite-fibres/ledger.md) · [review](arc03-finite-fibres/cdc-verification.md) | `1e9b57e` | A fibre can have a choice of origin. | [Where Is One?](arc03-finite-fibres/slice01-projections-and-torsors/artifacts/where-is-one.mid) |
| [Arc04](arc04-edge-transport/closing-report.md) · [ledger](arc04-edge-transport/ledger.md) · [review](arc04-edge-transport/cdc-verification.md) | `9bcd2ff` | The same endpoint can admit two lifts. | [Two Doors](arc04-edge-transport/slice01-checked-connections/artifacts/two-doors.mid) |
| [Arc05](arc05-cycles-and-holonomy/closing-report.md) · [ledger](arc05-cycles-and-holonomy/ledger.md) · [review](arc05-cycles-and-holonomy/cdc-verification.md) | `b898130` | Return maps depend on the rule and on traversal order. | [The Hinge](arc05-cycles-and-holonomy/slice02-holonomy-and-frames/artifacts/the-hinge.mid) |
| [Arc06](arc06-lifted-search/closing-report.md) · [ledger](arc06-lifted-search/ledger.md) · [review](arc06-lifted-search/cdc-verification.md) | `9c5ac78` | A requested register changes the shortest path problem. | [The Other Stair](arc06-lifted-search/slice01-lifted-search/artifacts/music/the-other-stair.mid) |

Eight slice ledgers contain 48 completed checks. The six arc ledgers contain 26. The [project ledger](ledger.md) records the final replay separately. The [original assignment](artifacts/acceptance/assignment.md) fixes the candidate and the roles.

- Luna (CC, GPT-6 High) wrote and tested the [new client](artifacts/acceptance/cc-return.md). The separate Sol reviewer caught that the first submission left the MIDI to a different reader. Luna added the timed check. Both Sol reviewers and the coordinator verified the revised program.
- Sol (CDC, GPT-6.1 High) independently replayed both packages and the mathematical oracles. A fresh GPT-6.1 Sol High reviewer examined the integrated result, graph reuse, provenance and each child decision. The coordinator reproduced the matrices, external clients, downstream tests, musical checks and the additional study, then reconciled the ledger.
- The two Rust versions each passed 114 debug, 114 release and 27 external README checks. In addition, the historical and new clients passed with six standalone group tests and 28 programs per compiler. All five earlier études regenerated byte for byte. The original MIDI reader and the integrated client both confirmed 13 attacks with matching releases in each part. Stable passed 1,131 downstream tests using a disposable mt-rs export and one unpacked provider.
- The graph operations use petgraph, including breadth-first traversal on the implicit lifted states. The [two small examples](artifacts/acceptance/graph-gap.rs) show why signed integral coefficients and full payload identity must survive those traversals. No new release dependency or imported code required a provenance change.

## Formal acceptance

On 28 December 2026 Duncan McGreggor explicitly accepted Project03 in the coordinating conversation.

> 1000% YES!! :-D I formally accept Project03!

This completes **GF16** following the independent technical decisions on 27 December. All sixteen [project criteria](ledger.md) are done. The original reviews retain their dates and their recommendations to Duncan. The coordinator rechecked all 27 README examples on stable and reproduced the accepted *Four Returns* output byte for byte at the unchanged release commit. [Review the accepted README](https://github.com/music-comp/discrete-maths/blob/9c5ac78a19640b1cc5a3d558245a2349b178c81c/README.md).

Duncan authorised the closeout commit and pushes of `planning` and `release/0.2.x`. Versioning, publication and changes to main remain separate decisions. The [acoustics integration notes](../project04-acoustics/arc01-multiples-and-ratios/closing-report.md) cover the later README and workflow reconciliation.
