# Project03 · Coordinating retrospective · 27 December 2026

[Sol’s review retrospective](artifacts/acceptance/sol/retrospective.md) · [Decision record](closing-report.md) · [Replay](artifacts/acceptance/README.md)

## Which musical distinctions survived the whole project?

Take the last four notes of *Four Returns*. As a pitch-class set they are exactly where we started. The selected rank agrees too. Yet each player has climbed twelve semitones. In *Confluence*, the two quartets agree on the pitch classes five times during the combined section, including the start. They play a common sounding pitch only at the last of those five points. These are concrete reasons to expose the projection, rank, transport rule and register to a caller who needs them.

Another distinction mattered in testing. The two spanning trees gave different signed-turn populations and the same subgroup. Both families rotate together under this rule. Reversing a product can go undetected in a cyclic group, so the independent tests also used noncommuting permutations. The zero signed count with a nonidentity return in *The Hinge* is the example I would keep at hand when teaching the distinction.

## Follow-through from the arcs

| Earlier record | What we did at this review | Owner and trigger |
|---|---|---|
| [Finite actions](arc01-finite-groups/cdc-retrospective.md) | Replayed the full pairing action, failed witnesses and actual T/I catalogue. Kept a noncommuting test. | A future action designer should estimate stored maps and pairwise checks before enlarging the domain. |
| [Transposition](arc02-generalised-transposition/cdc-retrospective.md) | Tested physical pitches with a repeated-step oracle including large signed inputs. Ran the docs from an external Cargo client. | The next API reviewer should retain these boundary cases when changing signed arithmetic or carrying periods. |
| [Fibres](arc03-finite-fibres/cdc-retrospective.md) | Used both compiler versions. Distinguished a choice of origin, a change of family and a change in register. | A future music adapter must declare which shifts it identifies before reusing the representatives. |
| [Edge transport](arc04-edge-transport/cdc-retrospective.md) | Packaged a clean commit, replayed both target routes and compared frames at the destination. | The integration owner should keep the Cargo entry point and all required neighbouring fixtures together. |
| [Cycles](arc05-cycles-and-holonomy/cdc-retrospective.md) | Checked a second tree, conjugacy and noncommuting loops. Preserved full pitch payloads in the search. | Re-run the double-triangle and two-node examples if changing graph backend or reducing search state. |
| [Lifted search](arc06-lifted-search/cdc-retrospective.md) | Checked the requested state separately from the composed route. Kept README execution separate from linting the library. Isolated planning records while acoustics advanced. | Recheck the package and downstream compatibility when the release owner changes the manifest, candidate or provider. |

## Two corrections in the acceptance work

1. My first combined runner treated Arc01’s independent tests as a binary. I put them in the Cargo integration test directory and required a passing test invocation. Both subsequent complete runs included all six tests.
2. The first CC program consumed two of the three supplied inputs. The separate reader checked the MIDI successfully. The independent reviewer still required direct evidence in that client, as specified in the assignment. Luna reconstructed timed events from the computed replay and both reviewers verified the change. The [first version](artifacts/acceptance/sol/composition-initial.rs) and [corrected version](artifacts/acceptance/composition.rs) keep the difference inspectable.

For the next connected example, I would name the assertion and consumer for each input before handoff. When several programs collectively demonstrate a contract, say which outputs cross the boundary between them. The independent reviewer can then challenge any shared assumption directly. This review provides no comparative measure of team or model efficiency.

The graph and provenance review found no outstanding release correction. The examples establish discrete, finite constructions under explicit hypotheses. Broader geometric generalisations, a change in mt-rs behaviour and perceptual claims about harmonic function would each need their own question and evidence. Duncan [accepted Project03](closing-report.md#formal-acceptance) on 28 December 2026.
