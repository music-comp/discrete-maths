# Dyadic reading frames in Open Tone Harmony

[Project02 research](README.md) · [DyadSpace and fixed dyads](dyad-space.md) · [Composition exercise](how-long.md) · [Rust check](reading-frames.rs) · [Output](reading-frames.txt)

Play C–G, release both notes, play D–A, release, then play E–B. You have played six notes, two at a time. When did the first chord end? Which two players, if any, had to know they were beginning the second one?

## Three propositions

Duncan McGreggor and Sophie agreed on these foundations in the Project02 discussion.

1. **The generative foundation of OTH is the stack of fifths and fourths.**
2. **The complete harmonic unit of OTH is the four-note chord.**
3. **The independently manipulable harmonic unit of OTH is the dyad.**

The first tells us where the notes come from. The second tells us when we can specify a complete harmony in the present system. The third gives the composer something to move, reverse, borrow, withhold, repeat or pass to another instrument. One can begin with the chord and divide it, or begin with two independent lines of dyads and discover the chords they make. Both directions matter.

Duncan called dyads the **DNA of OTH**. The useful part of the analogy is the idea of a reading frame. Start grouping a single ordered sequence one place later and a different set of units becomes available. Here we group in twos. The analogy concerns grouping, with no biological claim about how music is perceived.

## Half a scale

Within a common collection of $n$ pitch classes, two $k$-element sets $A,B$ satisfy

$$
|A\cap B|=2k-|A\cup B|\geq\max(0,2k-n).
$$

| Unit | Share of seven classes | Classes left | Least possible overlap in the unrestricted collection |
|---|---:|---:|---:|
| Dyad | 2/7 ≈ 29% | 5 | 0 |
| Triad | 3/7 ≈ 43% | 4 | 0 |
| Four-note chord | 4/7 ≈ 57% | 3 | 1 |

Three is the largest size at which two units can be disjoint. Four is the first size at which continuity of at least one pitch class is compulsory. Even pure stacks attain that bound. C G D A and A E B F♯ share just A. Restricting the vocabulary further can increase the minimum. Moving outside the common seven-note collection changes the question.

There are equally many three- and four-element subsets, $\binom73=\binom74=35$, by complementation. The asymmetry concerns how they can **meet**. The creative freedom gained by working with dyads comes from choosing their partners, order, orientation and separation in time. Simply repartitioning the same formal chord produces no new pitch-class set.

Duncan's comparison with triadic function is a composer's starting point. Cardinality proves the overlap result. Context can give a fragment a clear function or leave a complete chord ambiguous. Even a complete OTH pitch-class set can admit several generating stacks. The formal catalogue makes the underdetermination of a lone dyad particularly tangible. C–G has **16** possible formal partners.

## A chord across time

~~~text
Event             1           2           3
Played           C G         D A         E B
First reading     └── C⟨5⟩ ───┘
Second reading                └── D⟨5⟩ ───┘
~~~

D–A completes the preceding harmony and initiates the following one. The two outside pairs alone give the pitch classes of Cmaj7. The [lineage calculation](README.md#two-borrowed-dyads-and-their-possible-parents) finds seven possible connecting dyads. D–A alone gives two pure parents.

In the formal compatibility graph $D$, a vertex is an unordered dyad. For an observed sequence $q_0,\ldots,q_n$, each adjacent pair with $\{q_i,q_{i+1}\}\in E(D)$ determines the chord $H_i=q_i\cup q_{i+1}$. If every step qualifies, the sequence is a walk in $D$. A longer-range reading selects event indices first and applies the same test. Keep those indices with the answer. A failed step can be musically informative.

**A melody of dyads can simultaneously be a progression of chords.** The mathematical statement concerns recoverability. Whether the ear binds two events depends on such things as duration, intervening material, register, articulation, timbre, repetition and memory. The two recovered chords above share D–A but change two other pitch classes, so the progression is outside the one-semitone adjacency rule.

## Two frames, two hexagons

Number the generating stack from zero in the equations, with arithmetic on pitches modulo 12. For pure fifths take $g=7$, for pure fourths $g=5$. Put

$$
p_i=r+ig,\qquad d_i=\{p_i,p_{i+1}\},\qquad
\boxed{H_i=d_i\cup d_{i+2}}.
$$

Here $i$ indexes **notes in the generating stack**. The previous $q_i$ indexed **events in time**. To perform one frame, play every second $d_i$ in sequence. Consecutive $d_i,d_{i+1}$ overlap by one note and supply only three classes.

~~~text
Stack       C   G   D   A   E   B   F♯
Frame 0    [C   G] [D   A] [E   B]   ·
Frame 1     ·  [G   D] [A   E] [B   F♯]
~~~

For a finite stack, retain the unpaired boundary notes as context. There is no wraparound. Every four-note window begins in exactly one of the two frames.

| Positions counted from 1 | Frame | Formal pairs | Generated stack |
|---|---:|---|---|
| 1–4 | 0 | C G ∣ D A | C⟨5⟩ |
| 2–5 | 1 | G D ∣ A E | G⟨5⟩ |
| 3–6 | 0 | D A ∣ E B | D⟨5⟩ |
| 4–7 | 1 | A E ∣ B F♯ | A⟨5⟩ |

Now continue indefinitely in twelve pitch classes. Stepping within a frame shifts the dyad's starting pitch by $2g$, hence $+2$ for fifths and $-2$ for fourths. The subgroup generated by 2 in $\mathbb Z_{12}$ has order $12/\gcd(12,2)=6$ and index two. Starting one note later changes coset because $g$ is odd. Thus the pure dyad graph consists of exactly two six-cycles. Read each line cyclically.

~~~text
C–G    D–A    E–B    F♯–C♯   G♯–D♯   B♭–F
G–D    A–E    B–F♯   D♭–A♭   E♭–B♭   F–C
~~~

A reversed fifth is a fourth with the same unordered endpoints. Reading fourths traverses the same undirected cycles in the other direction, with the root label adjusted. The frame numbers are relative to the chosen start. The [Rust check](reading-frames.rs) tests all twelve starts and both generators against the actual formal partitions. The two-cycle result concerns pure edges. Alterations allow connections between these cycles.

## The woodwind sextet heard in two directions

Duncan described a roughly seven-minute movement anchored in E–B and C–G, awash with suspensions. While annotating the first movement he encountered the same relationship earlier in the sextet than he expected. These are his [four reported landmarks](../../artifacts/02-dyads-and-symmetry.md#the-last-chord-belongs-to-both-descriptions). The numbers below are **one-based generating positions** in C G D A E B F♯. They carry no rhythmic information.

| Landmark | Pairs normalised to stack direction | Positions | Vertical reading |
|---|---|---|---|
| Opening | C G ∣ D A | 12 ∣ 34 | C⟨5⟩ |
| Just before bar 38 | C G ∣ A E | 12 ∣ 45 | G⟨4 ♭3 ♭4⟩/C |
| Bar 38 | C G ∣ E B | 12 ∣ 56 | Cmaj7 collection, outside all 228 formal sets |
| Ending | C G ∣ B F♯ | 12 ∣ 67 | G⟨4 ♯3 ♯4⟩/C |

**Vertically.** Hold 12 in mind. Pair 23 shares G with it, leaving exactly 34, 45, 56 and 67 as disjoint consecutive pairs in the seven-note stack. All four occur. At bar 38 the actual order was **G C ∣ B E**, two fourths. The first pair turns over across the bar line. The second retains E and exchanges A for B. In the pure graph C–G and E–B span a short diagonal. In general the fifths on $r$ and $r+4$ give $\{r,r+4,r+7,r+11\}$, a major seventh.

**Horizontally.** Set the recurring C–G aside. Take alternate observations of the other pair.

~~~text
Observation          1        2        3        4
Second pair         D A      A E      E B      B F♯
Odd observations    D A ───────────── E B             D⟨5⟩
Even observations            A E ───────────── B F♯    A⟨5⟩
~~~

Every neighbouring pair in that list shares one note. A search confined to neighbouring observations therefore misses **both** pure harmonies. Taking alternate observations recovers them. Bringing C–G back supplies C⟨5⟩ with D–A. Supplying G–D from the generating stack yields G⟨5⟩ with A–E, completing the four-window table. **G–D is a reconstruction here.** The four observations give no evidence of a separately sounded G–D dyad. Nor do they establish literal score adjacency, a continuous pedal, compositional intent or perceptual grouping.

**At the ending.** The outer pairs 12 and 67 span the full seven-note stack. B F♯ C G has gaps 7, 6, 7. The closing sonority can also be read as Cmaj7(#11,no3). Duncan heard an arrival even with the third absent, and the same OTH symbol occurs earlier. The working hypothesis is that the history of the dyads helps the end of the generating stack sound like a destination. What in the music tells the listener to stop counting at seven?

The [earlier controlled comparison](../../artifacts/02-dyads-and-symmetry.md#a-way-to-listen-for-completion) varies whether A–E occurs as a unit over C–G. The [new exercise](how-long.md) asks whether orchestration can make the two horizontal readings audible with only two notes sounding at once. These are distinct listening questions. Both remain open.
