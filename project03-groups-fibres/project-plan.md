---
project: project03-groups-fibres
version: '1.15'
status: closed
depends-on: ["project02-remaining-maths", "music-comp-discrete-maths 0.1.0"]
blocks: []
related: ["project01-extract-general-maths", "music-comp/mt-rs project09-dyad-space-and-remaining-maths", "music-comp-mt 0.8.0"]
---

# Project03 · Groups, fibres and generalised transposition

[Project ledger](ledger.md) · [Listen to *Four Returns*](../artifacts/four-returns/Four-returns.mid) · [Instruction score](../artifacts/four-returns/README.md) · [Mathematical design and derivation](../artifacts/04-transport-and-holonomy.md)

## Two ways to reach the same chord

Start four players on C3 G3 D4 A4. Give them the first lap of *Four Returns* and ask them to meet halfway round it. One ensemble takes the first six changes forwards. The other starts from the **same sounding C chord** and follows the last six **base edges** backwards. Each change keeps three players still and moves the fourth by one semitone.

| Route | Sounding voices, low to high | MIDI | OTH |
|---|---|---|---|
| Opening | C3 G3 D4 A4 | 48 55 62 69 | C⟨5⟩ |
| Six up | C3 A♭3 F4 B4 | 48 56 65 71 | B⟨5 ♭2 ♭3⟩/C |
| Six down | B2 F3 C4 A♭4 | 47 53 60 68 | B⟨5 ♭2 ♭3⟩ |

Both arrive at {0, 5, 8, 11}. **One scalar step takes the second arrival exactly to the first.** The four players move by 1, 3, 5 and 3 semitones. We can hear what the choice of route has done before we give it a mathematical name.

To reproduce this comparison, use rows 0 through 12 of the first lap in the [transcript](../artifacts/four-returns/walk.txt), counting the opening as row 0. Starting twice at row 0, carry to the pitch-class sets of rows 1 through 6 and then, in a separate take, 11 down to 6. Copying the recorded voice numbers backwards would start in the wrong inversion. The [Rust experiment](../artifacts/four-returns/transport.rs) supplies the reference carry rule.

## Outcome and boundaries

Give a Rust caller the means to compute which symmetries fix an object, move by degrees of a supplied collection, distinguish states above one point, and calculate how a chosen path acts on those states. The caller can then answer which differences survive changing the local names of the states and which depend on how we move the voices. A worked musical example in the **crate README** should let a composer follow that argument from the first dyad to the octave return.

Build on [Project02](../project02-remaining-maths/closing-report.md) and the released [0.1.0 sources](https://github.com/music-comp/discrete-maths/tree/1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae/src). Reuse `CyclicSet`, `OrbitIndex`, `index_orbits`, `neighbour_displacements`, `uniform_shift` and `Graph` where their contracts fit. A lookup of known classes does not establish an action law. A sorted set cannot recover a stack, register or instrument assignment. Preserve the existing public APIs and their edge cases.

The [dyad argument](../artifacts/02-dyads-and-symmetry.md), [orbit catalogue](../artifacts/03-mathematics-in-mt-rs.md) and [transport design](../artifacts/04-transport-and-holonomy.md) supply the mathematical starting points. For the distinction between local musical motions and globally defined transformations, see Dmitri Tymoczko’s [*Generalizing Musical Intervals*](https://www.haralick.org/ML/Tymoczko_2009.pdf). Our choice of common-tone carry, selected OTH families and graph tests belongs to this project. Leave any stronger claim about equivalence to Tymoczko’s work for a separately sourced comparison.

- **Library** — finite permutations and actions, periodic ordered coordinates, projections and sections, bijections over edges, path composition, integral graph cycles and changes of frame. State enumeration limits before materialising large groups or lifted graphs. Keep musical constants in examples and tests.
- **Musical client** — [mt-rs 0.8.0](https://github.com/music-comp/mt-rs/tree/99dfc2d3467dce4cdadc79dd3065912e9bc434d5/crates/mt/src) supplies the reference catalogue, families, spelling, MIDI bounds and common-tone example inputs. Run comparisons in an external Rust client. Keep the dependency one way. An mt-rs migration, CLI changes and a paired project need separate decisions.
- **Limits** — start with the existing simple graph and invertible transports. Leave filled faces, curvature, general manifold or category libraries, variable-cardinality voice matching, new OTH rules and listening claims open. A loop on this graph alone establishes no local curvature.

## Roadmap

[Arc01](arc01-finite-groups/closing-report.md) closed locally at `0a452fe` with [independent composition review](arc01-finite-groups/cdc-verification.md). [Arc02](arc02-generalised-transposition/closing-report.md) closed locally at `e1fee0f`. [Arc03](arc03-finite-fibres/closing-report.md) closed locally at `1e9b57e`. [Arc04](arc04-edge-transport/closing-report.md) closed locally at `9bcd2ff`. [Arc05](arc05-cycles-and-holonomy/closing-report.md) closed locally at `b898130`. [Arc06](arc06-lifted-search/closing-report.md) closed locally at `9c5ac78`. All six arcs have been pushed. Duncan [formally accepted Project03](closing-report.md) on 28 December 2026. All sixteen project criteria are complete. Each arc delivers a public capability in `music-comp-discrete-maths`, tested Rust examples, rustdoc and a runnable addition to the source README. Module names and representation choices belong to the relevant arc. The order below is for delivery. Inputs identify actual dependencies.

| Arc | Capability and destination | Inputs | Musical demonstration |
|---|---|---|---|
| 01 · What stays fixed? | In finite algebra, construct checked permutations, generate bounded finite groups and compute an action’s orbits, stabilisers and kernel. Include a witness carrying one point to another when reachable. | Existing finite and cyclic operations, labelled dyad partitions and 0.8.0 catalogue | Relabel C–G and D–A. Recover three pairings and the eight symmetries preserving one. Compare with the 14 pitch-set orbits. |
| 02 · What counts as a step? | In cyclic and traversal operations, transpose by signed degrees within a periodic collection and between two equal-sized collections with explicit alignment. Retain period carry per physical voice. | Existing cyclic arithmetic and traversal, independently usable without group enumeration | Compare a chromatic shift, a chord-scale step and a change of scale under two alignments. For period 8 and residues {0, 3, 5}, step from 5 to 8 and back. |
| 03 · What lives above a chord? | In finite fibres, validate a projection, enumerate its inverse images, select a section and express a freely and transitively acted-on fibre relative to a chosen origin. | 01 for actions, 02 for registered representatives | Project the two arrivals above. Recover separate quartal and quintal four-cycles at each vertex. Change zero without moving a player. |
| 04 · What does a route do? | Over `Graph`, validate mutually inverse edge bijections, compose walks, lift from a chosen start and compare paths with shared endpoints. | 03 for fibres, existing graph, 02 for the musical carry check | Take both six-edge routes. Compare with a second rule that carries each local index unchanged. |
| 05 · What survives relabelling? | In graph and transport operations, expose oriented fundamental cycles, their integral edge coordinates, loop permutations, the subgroup they generate and vertex-wise changes of frame. | 01, 04 and petgraph traversal of each component | Compute the 373 fundamental returns. Separate the common-tone rule’s order-four group from the index-preserving rule’s trivial group. |
| 06 · Can we compose a specified return? | Support shortest constrained walks to a requested fibre state via a lifted graph and existing path operations. Deliver a packaged performance example and the complete README walkthrough. | 02–04 for the search, 05 for the return classification, archived score for exact replay | Find a shortest ascending route from C⟨5⟩ to C⟨5⟩/D. Replay the original route four times, keeping the performers distinct. |

## Mathematical contracts across the arcs

### Actions and scalar motion

State what acts and what it acts on. Use function composition with the rightmost map applied first. In the action of S₄ on three pairings of four labels, the stabiliser of one pairing is dihedral of order eight. The kernel fixing **every** pairing has order four. Keep the 24 acting elements distinguishable even though they induce just six permutations of the pairings. The twelve transpositions and twelve reflections of pitch classes form a separate action. Check identity and compatibility with multiplication. Reject invalid permutations, non-actions and incomplete closure at the resource limit.

For a nonempty collection of n distinct residues in period m, write its increasing lift as aᵢ with aᵢ₊ₙ = aᵢ + m. Define tₖ(aᵢ) = aᵢ₊ₖ. This gives tₙ(x) = x + m. On C⟨5⟩, T₁ adds one semitone to each voice, while t₁ sends (48,55,62,69) to (50,57,67,72). A four-step return shifts each player by an octave. An integer action on the unbounded lift, a cyclic action after quotienting and a partial operation inside MIDI limits have different laws.

For aligned collections A and B of equal size and period, send aᵢ to bᵢ₊ₖ. State the origins and the signed offset. With the same intermediate indexing, offsets add under composition and negate on reversal. Changing the alignment can change the sounding result. Keep degree movement, ambient translation and the particular map chosen along an edge separately callable. For example, translating the collection and all its voices by the same amount commutes with taking a degree step in the corresponding collection. Reflection reverses the step. Test the identities across the period seam.

### Fibres and transport

A projection forgets information. A section picks one representative per base point. A fibre can be empty or uneven in size, while a bijection across an edge requires equal sizes. A free transitive action makes the fibre a torsor, meaning there is a unique group element between any two states. Distinguish this extra structure from a bare projection.

For the demonstration take four representatives in **each** family modulo one common octave displacement. Separate the seed from the direction of enumeration. Quartal indexing normally counts predecessors. Use successor coordinates when comparing both families. Retain an integer lift to render the piece. For a registered target, search within explicit pitch bounds and key each vertex by the actual lifted state. For a target up to octaves, the finite fibre suffices. Report an exhausted search budget separately from proven unreachability. Independently shifting one voice by an octave can change the spacing class.

For each directed edge x → y let Pₓᵧ carry states over x to states over y. An empty walk acts identically. Reversal gives the inverse. Walking p then q gives P(q)P(p). A closed walk gives a permutation at the starting point, its holonomy. The common-tone rule holds three voices and moves one by ±1 into a vacant class, preserving cyclic order. Check that taking a scalar step commutes with carry on its valid domain. The alternative rule that keeps the supplied local index fixed along every edge makes each loop act identically. This changes the transport itself.

### Gauge and cycles

If new coordinates are gₓ times old coordinates, then P′ₓᵧ = gᵧ Pₓᵧ gₓ⁻¹. Products around a loop change by conjugation at the start. For cyclic successor coordinates, moving the **origin** forward hₓ means subtracting hₓ from the labels. The edge offset becomes a′ₓᵧ = aₓᵧ + hₓ − hᵧ. The sum around a loop is unchanged. Include a noncommuting example so that a reversed multiplication order cannot pass unnoticed.

A spanning forest gives E − V + c fundamental cycles for c components. Retain both the signed edge counts and the ordered walks based at a common root in each component. The former suffice for additive offsets. The latter are essential for noncommuting transports. Check zero boundary and unique reconstruction of integral circulations. A binary cycle space loses sign and repeated traversal.

For the selected common-tone rule a closed walk has signed displacement sum divisible by 12. One scalar step across the four distinct classes contributes 12 in total. A common octave contributes 48. Thus the shift in successor coordinates is the signed sum divided by 12, reduced modulo four. This predicts all 373 fundamental offsets independently of multiplying edge maps. A single ascending lap realises a generator. Its inverse has the opposite shift. Four laps recover the starting state in the quotient and raise every physical voice by twelve.

## Definition of done

A fresh client using the packaged candidate follows the entire musical argument through the public API. It classifies the starting set, builds the two selected fibres, compares the midpoint routes, predicts and finds a requested return, changes frames and replays the original piece. Carry the computed objects between stages. Compare against an independently derived signed count, the archived transcript and the existing Rust MIDI reader. Preserve the original score and credit. A different equally short route is a valid search result. Reproducing the composition requires its exact route.

- Build with Rust 2024 on 1.91.0 and stable. Run the [existing CI checks](https://github.com/music-comp/discrete-maths/blob/1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae/.github/workflows/ci.yml), extend the explicit release-test list and cover the chosen release branch when opened. Include shipped examples and their inputs in the Cargo package allowlist. Verify the unpacked package away from the source tree and run every README example.
- Prefer direct petgraph operations, then compositions. Use a documented gap and minimal counterexample for retained custom graph logic. Revisit the [Rust survey](../artifacts/05-rust-library-survey.md) at the relevant decision. Keep any new dependency justified by coverage, maintenance, licence and compiler support. Preserve upstream history, credit and notices for imports. All new automation, probes, fixtures and checks use Rust. Historical non-Rust helpers remain archival.
- Close each arc independently and reconcile every finding. At project acceptance reproduce the connected demonstration from one candidate and walk the [ledger](ledger.md) row by row. A failed composition requires remediation or an agreed scope change. Record the independent review and Duncan’s explicit acceptance in `closing-report.md`.

## Authority and acceptance

Duncan accepted the assembled candidate `9c5ac78` on 28 December 2026 after independent review. This closes the project and the Autonomous Mode run. The following records the original assignment and decision boundary.

Duncan authorised Autonomous Mode for the local Project03 acceptance run using the same OpenAI Codex configuration. The coordinator owns the handoff, integration, musical checks and final records. GPT-6 Luna High implements a fresh public composition client. GPT-6.1 Sol High directs and independently reviews that work and the full ledger. A fresh GPT-6.1 Sol High reviewer separately tests the assembled candidate and all six child closes to avoid relying on the client author or the coordinator. Follow the [acceptance assignment](artifacts/acceptance/assignment.md) and preserve attributed verification and retrospective records. Stop at Duncan’s explicit decision on GF16.

Default Two-Contributor Workflow. Duncan is Operator and co-designer. This coordinating chat owns programme direction, arc planning and the first handoff with Duncan. At kickoff the designated CDC context contributes to arc design, prepares slices, reviews CC’s work independently and coordinates acceptance. A separate CC context implements, tests and reports proposed completion. Keep feedback flowing both ways. Escalate changes to the mathematical contract, scope, dependencies, cross-repository work or acceptance criteria to Duncan before proceeding.

Open arc and slice plans and sibling ledgers when the corresponding work is near. Put durable slice evidence in the owning `artifacts/`. CDC records independent slice review in `cdc-verification.md`. CDC assembles each arc close. A fresh reviewer or Duncan checks composition and records attribution in the close. The project gate requires independent review plus Duncan’s acceptance. Prior Autonomous Mode runs confer no authority here.

## Version History

- **1.0 · 27 December 2026** — Initial six-arc roadmap following Project02. Duncan chose the short directory name. The two routes through *Four Returns* connect the action on a single collection to the choice of transport between collections.
- **1.1 · 27 December 2026** — Open Arc01 with a dedicated worktree and independent action-law and package checks.
- **1.2 · 27 December 2026** — Arc01 closed locally after independent review of the packaged finite action API and mt-rs compatibility. Preserve the distinction between source elements and induced maps. Arcs02–06 retain their original boundaries. The next unstarted capability is generalised transposition.
- **1.3 · 27 December 2026** — Open Arc02 after CI on 0a452fe. Use registered origins to make alignment and register explicit.
- **1.4 · 27 December 2026** — Close Arc02 locally at e1fee0f. [Two Ways Home](arc02-generalised-transposition/slice01-aligned-scales/artifacts/README.md) demonstrates registered alignment. GF03 remains a final-candidate check. Arc03 is unstarted.
- **1.5 · 27 December 2026** — Open Arc03 after CI on e1fee0f. Check separate family projections and the coarser pitch-set projection.
- **1.6 · 27 December 2026** — Close Arc03 locally at 1e9b57e. [Where Is One?](arc03-finite-fibres/slice01-projections-and-torsors/artifacts/README.md) separates choices of origin from family changes. Replay GF04 on the final project candidate. Arc04 is unstarted.
- **1.7 · 27 December 2026** — Open Arc04 after CI on 1e9b57e. Compare common-tone and index-preserving connections along the two routes.
- **1.8 · 27 December 2026** — Close Arc04 locally at 9bcd2ff. [Two Doors](arc04-edge-transport/slice01-checked-connections/artifacts/README.md) compares both routes and both edge rules. Replay GF05 and GF06 on the final candidate. Arc05 remains unstarted.
- **1.9 · 27 December 2026** — Open Arc05 after CI on 9bcd2ff. Separate signed circulations from ordered generator walks.
- **1.10 · 27 December 2026** — Close Arc05 locally at b898130. [The Hinge](arc05-cycles-and-holonomy/slice02-holonomy-and-frames/artifacts/README.md) separates additive counts from ordered returns. Keep GF07–09 open for project replay. Arc06 remains unstarted.
- **1.11 · 27 December 2026** — Open Arc06 after hosted CI on b898130. Isolate planning writes during parallel acoustics work. Project03 retains release/0.2.x.
- **1.12 · 27 December 2026** — Close Arc06 locally at 9c5ac78 with both [performance and counting checks](arc06-lifted-search/slice02-four-returns/artifacts/README.md). All six arcs have local closes. Project acceptance is pending.

- **1.13 · 27 December 2026** — Begin the final-candidate replay after [Arc06 CI](https://github.com/music-comp/discrete-maths/actions/runs/52160392400). Preserve the concurrent acoustics work.
- **1.14 · 27 December 2026** — Reproduce GF01–GF15 on 9c5ac78 and record the [independent review](artifacts/acceptance/independent-review.md), [listening study](artifacts/acceptance/confluence.md) and [decision record](closing-report.md). Keep GF16 open for Duncan.
- **1.15 · 28 December 2026** — Record Duncan’s [formal acceptance](closing-report.md#formal-acceptance), complete [GF16](ledger.md) and close Project03 at `9c5ac78`.
