# DyadSpace as a first-class representation of OTH

[Research index and graph proof](README.md) · [Reading frames](dyadic-reading-frames.md) · [Exercise](how-long.md) · [Fixed-dyad Rust probe](fixed-dyad.rs) · [Transcript](fixed-dyad.txt)

**Agreed direction.** Give composers and analysts direct access to dyads as a space of their own in mt-rs. Extract every remaining reusable mathematical operation into discrete-maths. The call sites below are design sketches. The production libraries at the [research revisions](README.md#reproduce-the-result) do not supply the proposed API.

## Three ways into the same music

| Representation | Starting material | A composer's question |
|---|---|---|
| `PcStack` | An ordered stack with a generating direction | How was this harmony made? |
| `BaseSpace` | A complete four-class chord | Where can one voice move by a semitone? |
| `DyadSpace` (proposed) | An independently chosen pair | What can complete this pair, and what can survive as its partner changes? |

The three [foundational propositions](dyadic-reading-frames.md#three-propositions) give these questions equal standing. Generation still begins with a stack. The same harmonic collection can be a vertex in one space and an edge in another.

**Keep the information needed for each question.** The existing `Dyad` describes an oriented, spelled two-note stack. C–G and G–C are different instructions to players. A proposed `PcDyad` reduces both to the sorted distinct pitch classes [0,7]. A graph vertex must also belong to the formal catalogue, with interval class 4, 5 or 6. Retain the original `Dyad` alongside that projection when spelling and direction matter. Even a tritone can mean a diminished fifth or an augmented fourth.

The existing `DyadPair` preserves two selected units, including borrowed pairs. A `PcChord` describes an unordered legal collection, `PcStack` a traversal, and `VoicedChord` a physical realisation. A query can establish persistence of two pitch classes. To claim that the same players sustained the same pitches we need register, event duration and voice identity.

For four legal classes in circular order $u,v,w,x$, the formal pairs are $\{u,w\}$ and $\{v,x\}$. Swapping the pairs and independently reversing them gives the eight allowed pitch-class orders. This is the order-eight stabiliser of a partition in $S_4$. The other two partitions account for the remaining sixteen permutations. See the [proof including altered stacks](../../artifacts/02-dyads-and-symmetry.md#why-it-works-for-altered-chords-too).

## Ask about partners before asking about paths

The examples use hypothetical Rust syntax. The `dyad!` shorthand stands for a checked pitch-class input. The macro, constructors, collection types and error signatures remain open.

~~~rust
let space = DyadSpace::new();
let cg = dyad!(C, G);
let da = dyad!(D, A);
let eb = dyad!(E, B);
let b_fs = dyad!(B, FSharp);

let partners = space.neighbours(cg);
let opening = space.chord(cg, da);
let sources = space.common_neighbours(cg, eb);
~~~

* `neighbours` asks for all 16 formal partners of C–G. A partner is a dyad, so this query also enumerates 16 complete harmonies.
* `chord` checks the selected partition and returns the corresponding pitch-class chord when there is an edge. C–G with D–A gives the collection of C⟨5⟩. Choosing a symbol, inversion or bass requires more information.
* `common_neighbours` asks for every possible shared dyad. C–G and E–B have [seven answers](README.md#two-borrowed-dyads-and-their-possible-parents), including the uniquely all-pure D–A connection. Keep all answers. Map them back to the existing `DyadPair::lineages` presentation with descending pure-parent count, then ascending shared pair, retaining endpoint order and both symbols. A shortest-path search loses two-step readings when a direct edge exists.

A failed pairing deserves an explanation. Among the 315 unordered disjoint pairs of formal dyads, 228 are edges, 48 have a legal union under a different partition, and 39 fall outside the chord catalogue. For example, C F♯ D G♯ has permitted steps 6, 8, 6. Both C–G♯ and D–F♯ are valid vertices, yet pairing them misses the formal C–F♯ and D–G♯ partition of that same set. Two valid vertices can also overlap, as D–A and A–E do. Never silently replace a composer's grouping with the formal grouping of its union.

## Holding a dyad still

~~~rust
let held = space.holding(cg);
let paths = held.shortest_paths(da, b_fs);
let required = held.separators_between(da, b_fs);
~~~

With C–G fixed as a formal pair, take D–A to B–F♯ by the ordinary OTH one-semitone rule. The vertices in this view are the **changing partners**. Restore C–G to each to obtain a progression of complete chords. The result contains 16 vertices, 20 edges and exactly eight shortest routes of six steps. One playable route holds C3 and G3 throughout.

| Step | Other two voices | Motion |
|---:|---|---|
| 0 | D4 A4 | Opening |
| 1 | E♭4 A4 | D rises |
| 2 | E4 A4 | E♭ rises |
| 3 | F4 A4 | E rises |
| **4** | **F4 B♭4** | **A rises** |
| 5 | F4 B4 | B♭ rises |
| 6 | F♯4 B4 | F rises |

The [eight paths](fixed-dyad.txt) factor into four shortest approaches to F–B♭ and two exits. On the way in, A can rise at any of four steps while D rises three times. On the way out, either voice can move first. The collection at step 4 is that of **B♭⟨5⟩**, whose open order is B♭ F C G. The table voices it differently.

Is that middle harmony an accident of minimising the distance? Isolating each vertex in turn and asking whether the endpoints still communicate gives a stronger result. Only [2,9], [5,10] and [6,11] break connectivity. Discard the endpoints. **F–B♭ is the sole internal vertex required by every route**, including longer ones. The proposed `separators_between` returns the individually unavoidable internal vertices. A set of several vertices whose joint removal disconnects the endpoints is a different query.

The sextet suggested the endpoints. The graph experiment adds restrictions. It assumes that C–G remains a formal pair, that every intermediate harmony is legal and that each move changes a single pitch class by a semitone. Bar 38 already exceeds those restrictions. This example gives the composer a possible counterpoint to the piece and makes no claim about a missing bar in the score.

## Why the 600 moves divide exactly

Let $D$ denote the compatibility graph and $B$ the base graph. For each dyad $h$, take the subgraph $B_h$ of $B$ induced by the chords with $h$ in their formal partition. Label each such chord by its other dyad $x\in N_D(h)$. This last identification is one-to-one.

Every chord lies in two views, one for each of its dyads. Every edge belongs to **exactly one** view. Moving a single point a semitone to a vacant site preserves the circular order and therefore the opposite-rank pairing. Exactly one pair is untouched. Sharing both pairs would identify the two chords. Consequently

$$
E(B)=\bigsqcup_{h\in V(D)} E(B_h).
$$

| Interval class of fixed pair | Views | Chords per view | Edges per view | Connected | Diameter |
|---:|---:|---:|---:|---|---:|
| 4 | 12 | 13 | 18 | Yes | 6 |
| 5 | 12 | 16 | 20 | Yes | 8 |
| 6 | 6 | 18 | 24 | Yes | 8 |

The vertex count with multiplicity is $12(13)+12(16)+6(18)=456=2(228)$. The edge count is $12(18)+12(20)+6(24)=600$. The [probe](fixed-dyad.rs) constructs all 30 views using mt-rs adjacency, rejects duplicate chord edges and reports the count and connectivity of each class. The independent [whole-graph comparison](README.md#counting-two-ways) gives the same total.

There is a second construction. Define $M$ on the dyads by joining pairs that share one pitch class and move the other by one semitone. Then $B_h$ is isomorphic to the induced subgraph $M[N_D(h)]$. Indeed the fixed pair contributes two common classes, so the third common class and the moving semitone must come from the partners. Equivalently, place two indistinguishable tokens on distinct vertices of $M$, allow one to move along an edge at a time, and restrict configurations to edges of $D$. This recovers $B$. This equivalence follows from the adjacency criterion. The probe constructs the first description directly.

A sequence of legal base moves gives consecutive incident edges in $D$. Three distinct edges around the same centre need not form a walk in $D$ in that order. After traversing the middle edge away from the centre one cannot take the third edge from the centre. A sustained dyad with a moving partner and a succession of dyads completing one another are different compositional gestures.

## Give sequences a place in the API

~~~rust
let sequence = DyadSequence::new([
    dyad!(C, G), dyad!(D, A), dyad!(E, B),
]);
let harmonies = space.implied_chords(&sequence);
let frames = space.reading_frames(&stack);
let analysis = space.analyse(&sequence);
~~~

* `implied_chords` examines successive events. Here it recovers C⟨5⟩ from events 1–2 and D⟨5⟩ from 2–3, using the pure quintal labels for illustration. Preserve repeated events, unsuccessful comparisons and their positions.
* `reading_frames` takes an ordered generating sequence, potentially longer than a four-note `PcStack`. Return both offsets, the source positions of each pair and any leftover notes. The caller should distinguish a finite phrase from a cyclic generator.
* `analyse` could group readings by event indices and relationship. The [sextet example](dyadic-reading-frames.md#the-woodwind-sextet-heard-in-two-directions) needs events 1 and 3, then 2 and 4. An analyst should be able to specify the stride, a maximum gap or a voice or instrumental grouping. Arbitrary distant coincidences have little evidential value by themselves.

Preserve separate evidence for explicitly simultaneous harmonies, successive and interleaved implications, possible parent chords, missing connecting dyads and independent borrowing. A list of pitch-class pairs without durations cannot establish simultaneity. A generated completion should carry its origin so that it can never appear among the reported events. Several readings may be valid at once. The search boundary, treatment of rests, repeated attacks and ties, and representation of musical time remain design questions.

## Where the work belongs

**discrete-maths** supplies reusable mathematics. Prefer petgraph operations and compositions for graph storage and traversal, common neighbours, induced or filtered views, line graphs, constrained paths, articulation points and connectivity checks. Preserve deterministic enumeration and all equal shortest paths. Evaluate what can be composed before adding any custom algorithm. The existing `Graph::two_step_walks` already reproduces all 4,260 ordered lineage records in the [comparison](README.md#the-complete-comparison).

**mt-rs** defines the legal vertices and partitions, labels the edges, chooses family and spelling, preserves borrowed pairs, maps results to musical events and realises pitches in register. Keep existing symbols, orientation, ranking, parsing and CLI behaviour testable against that record. A public `DyadSpace` can share the existing chord catalogue with `BaseSpace`.

Project02 now includes extraction of every remaining reusable operation and this first-class musical representation as an agreed direction. See [the broader inventory](remaining-maths.md). Exact signatures, implementation order and how much temporal analysis belongs in the first release remain open. The wider work on group actions, fibres, transport, holonomy and teaching remains tentatively Project03.
