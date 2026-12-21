# 6 · What belongs in discrete-maths?

[The discrete mathematics of music](README.md) · Research direction recorded 21 December 2026

Duncan's objective is a reusable Rust library for the discrete mathematics of music. mt-rs will be its first consumer. Other people should be able to use the underlying operations without adopting the OTH system or importing a music-theory application. This record preserves the three horizons and some proposals for evaluating them. It opens no implementation project and makes no package or API commitments.

## Near term · Extract the general mathematics

**Direction.** Move as much reusable mathematics as possible out of mt-rs, including mathematics inherited from the original fork. Make mt-rs depend on discrete-maths. The reverse dependency would prevent independent use.

A practical boundary is to ask which statements remain true when the example changes from a chord to a rhythm. A rotation of four chord-scale gaps and a rotation of four inter-onset durations have the same algebra. A spelling for the third member of a fifths stack requires musical conventions. A graph algorithm should be usable when vertices are durations, pitch sets, instrument assignments or abstract identifiers.

| General mathematical work in discrete-maths | Musical interpretation in mt-rs |
|---|---|
| Residues with a specified modulus, cyclic differences, rotations and prefix sums | Twelve-tone pitch classes, scientific octaves, letter names, accidentals |
| Finite permutations, orbits, stabilisers, canonical representatives | T/I and PLR vocabulary, Forte tables, root and dual selection |
| Subsets, partition preservation, intersection and enumeration | Legal stack families and the decision to count two dyads as one harmony |
| Graph construction from a relation, distances, path multiplicities and centrality | Chord vertices, the one-semitone relation, named regions and cadence rules |
| Costed assignment, rank matching, reconstruction of best paths | Voice constraints, playable ranges, melody generation and musical tie policies |
| Finite fibres, bijections, path composition, holonomy | The selected inversion cycles and common-tone transport |

Those boundaries are hypotheses. A reusable music-specific operation may deserve a place in this library even if it has no immediate nonmusical use. Conversely, shipping a wrapper for every arithmetic expression can make the implementation harder to read.

### Suggested first experiment

Choose cyclic gaps and reconstruction. Give it an ordered list of distinct residues around a circle of circumference $m$. Compute the forward gaps including the wrap, check their sum is $m$, choose a new starting point and reconstruct. For C D G A the answer is 2, 5, 2, 3. For a rhythm with attacks at 0, 2, 7 and 9 on twelve pulses, the gaps are identical. Exercise more than one modulus. Define the empty, singleton, duplicate and unsorted-input cases explicitly. Keep the original ordering available to callers that need it.

Inventory the original and later modules in [the source survey](03-mathematics-in-mt-rs.md#other-mathematics-including-inherited-modules). For each candidate trace provenance, domain assumptions, public types, errors, numeric bounds, ordering guarantees, callers and fixtures. Test existing and extracted versions on the same inputs. Migrate callers without breaking `music-comp-mt` or its CLI. Check feature combinations, serialisation, published-package builds and downstream consumption outside either source tree. The original 0.7.2 release and the musical replay give concrete baselines.

## Medium term · Use petgraph wherever possible and fill the gaps

**Direction.** Replace custom graph operations with petgraph calls wherever coverage and correctness allow. Identify the weakest mathematical fields in the new library. Supply fundamental operations even where mt-rs has no present caller. Continue to assess other projects against actual needs.

Start with the [operation-by-operation comparison](05-rust-library-survey.md#the-petgraph-opportunity). Prefer a direct upstream operation, then a composition of upstream operations, then a compatible extension. Give every retained custom graph algorithm a specific reason and a minimal example the upstream route could not handle. Keep OTH domain choices on the musical side. A future library user should not have to generate 228 chords to compute a graph distance.

For the broader coverage review, distinguish what the library implements from what the ecosystem offers. Test small mathematical laws before ranking fields by number of functions.

| Candidate gap | Smallest useful exercise |
|---|---|
| General finite actions | Enumerate the orbit and stabiliser of a point, verify the product of their sizes and handle a nonfaithful action |
| Equivalence and partitions | Enumerate the three pairings of four objects and transport a partition under a relabelling |
| Cyclic arithmetic | Test non-prime moduli, negative displacement, winding and periodic patterns with repeated rotations |
| Metric and assignment primitives | Compare exact matching, ties, repeated values and incompatible cardinalities against exhaustive tiny cases |
| Finite transport | Check identities, reverse edges, path composition, change of frame and loop offsets |
| Topological foundations | Build an oriented boundary map and verify that the boundary of a boundary is zero before implementing homology |

These suggested priorities are provisional until an inventory of the extracted library exists. Keep worked examples for basic operations regardless of whether mt-rs calls them. The external survey should record versions, mathematical coverage, failure cases and what changed between reviews.

## Long term · Deeper mathematics, teaching and upstream work

**Direction.** Develop intermediate and advanced mathematical capabilities, support OTH pedagogy, and write mathematics tutorials for musicians and programmers. Where an existing library nearly fits, consider implementing the missing capability upstream so discrete-maths can adopt it. If an import becomes the better option, preserve full relevant Git history, authorship, licences, credit and the upstream revision. Verify provenance survives repository moves and packaging. Decide on individual contributions and imports with maintainers and the project owner when a real case exists.

A teaching sequence could begin with listening to C⟨5⟩ and A⟨4⟩/C. Then label the stack, count the orders, discover the paired diagonals, walk one graph edge, and play [Four Returns](four-returns/README.md). At that point the question “Why did we come back in a different inversion?” supplies a reason to introduce group actions, connections and gauge freedom. Let code and sound test each step. The advanced material could go on to compare different transports, quotient spaces, filled harmonic complexes and their invariants.

## Research questions worth keeping open

- Can we give a generative natural-scale rule for altered stacks that predicts something beyond parent-set containment?
- How does perceived nearness vary across inversions, dual voicings, instrumental assignments and registral changes?
- When does borrowing two dyads preserve the source pairings? What musical freedom appears after relaxing that condition?
- Which graph cycles express commuting musical operations and should become faces? Which must remain audible as nontrivial returns?
- How much of the finite transport story survives changes in chord cardinality, unequal temperament, repeated pitch classes or voice crossings?
- Which mathematical abstractions make the music easier to explain, and which are better left in the proofs?

A later account of OTH should include the successful and abandoned compositional experiments in Duncan's own chronology. The present finite results establish a baseline for that conversation.
