# 4 · Returning to a chord in a different inversion

[The Algebra and Geometry of Harmony](README.md) · Mathematical experiment · 21 December 2026

**Start by [playing Four Returns](four-returns/Four-returns.mid).** Each change moves a single voice up one semitone. Each phrase visits the same pitch-class sets. The first time the opening harmony comes back, D is in the bass. On the next two returns the bass is G and then A. On the fourth, C comes back and all four voices are an octave higher.

The base graph and scalar inversion come from mt-rs 0.7.2. The edge transport, search and assertions live in the [separate experiment](four-returns/transport.rs). The gauge and categorical descriptions below are mathematical consequences or proposals. The release has no general connection, gauge field, curvature or holonomy API.

## Downstairs and upstairs

Let $B$ be the legal 228-vertex graph. Let $E$ contain registered voicings with four distinct classes that project into $B$. The map $\pi:E\to B$ forgets register and order and keeps the pitch-class set. For example,

$$
\pi(48,55,62,69)=\{0,2,7,9\}.
$$

A full fibre $\pi^{-1}(x)$ can contain many spacings. For this experiment choose the standard four quintal and four quartal representatives above $x$. Treat each family separately, identifying uniform shifts by whole octaves. Raising just one voice an octave can change the family. This is a substantial distinction from independent octave equivalence of every note.

[Scalar motion](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/fiber.rs) moves every voice to its next chord-scale member. In the following example lower-case $t_1$ denotes that operation, and upper-case $T_1$ denotes ordinary chromatic transposition.

| Operation | Voicing | What changes? |
|---|---|---|
| Initial | C3 G3 D4 A4 | C⟨5⟩ |
| $T_1$ | C♯3 G♯3 D♯4 A♯4 | Base vertex |
| $t_1$ | D3 A3 G4 C5 | Position above the same vertex |

For a safe register, $\pi t_1=\pi$, $t_{-1}=t_1^{-1}$ and $t_1^4(v)=v+12(1,1,1,1)$. The [quartal cycle](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quartal/voicing.rs) counts predecessor steps. From the same seed its step $k=1,2,3$ equals successor step $4-k$ lowered a uniform octave. The family also depends on the seed. Merely changing the direction of iteration cannot turn an arbitrary fifths seed into its dual fourths seed.

Finite MIDI bounds make these partial operations. To discuss an unrestricted group action one may work in integer pitches and quotient by uniform octaves. Each chosen family then carries a free transitive $C_4$ action. A choice of which voicing to call zero identifies it with the group.

### A useful distance identity

Each voice occupies a different class. The four successor gaps cover the circle once, so the sum of distances travelled is always 12. For $U_k=t_1^k(v)$, the [verification routine](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/verification.rs) measures $U_0\to U_1\to U_2\to U_3\to U_0$ as **12, 12, 12, 36**. Its last arrow goes back to the original register. Continuing forward $U_3\to U_4$ instead costs 12. The cumulative change after all four forward steps is 12 per voice. A single step can divide its 12 semitones unevenly.

The existing [fibre/mode check](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/modes.rs#L713-L751) checks bass-indexed rotations of a step sequence. The [geodesic example](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/examples/geodesic.rs#L352-L425) chooses low-cost intermediate voicings with fixed endpoints. A transport for every edge requires a further choice.

## Move between fibres

For adjacent vertices $x,y$, hold the three common pitches exactly where they are. The class lost from $x$ identifies a unique voice. Move it one semitone towards the class gained in $y$, including B↔C across octaves. Call the result $P_{xy}(v)$. This is a candidate for discrete parallel transport.

There are 600 undirected edges. Check both directions and eight representatives per source. The [Rust probe](four-returns/transport.rs) verifies all $600\times2\times8=9{,}600$ cases.

| Assertion | Musical reading |
|---|---|
| $\pi(P_{xy}v)=y$ | Arrive at the requested harmony |
| Exactly one target representative matches up to global octaves | Stay in the selected fibre cycle |
| Source and destination names have the same family | Preserve the fourths or fifths perspective |
| $\lVert P_{xy}v-v\rVert_1=1$ | Move one semitone in total |
| $P_{yx}P_{xy}v=v$ | Retrace a step exactly |
| $P_{xy}t_1v=t_1P_{xy}v$ | Invert first or transport first with the same result |

These checks exhaust the selected representatives at the chosen register. Shifting everything a whole octave commutes with the pitch changes wherever MIDI permits. The inversion compatibility also has an intuitive explanation. A one-semitone move to an empty class cannot overtake another point on the twelve-note circle. Cyclic order survives.

## The shortest ascending return to the next inversion

The search is breadth first on **registered voicings**, bounded by 12 moves and restricted to ascending steps. A visited set keyed only by the base chord would discard the destination as already visited. The first lap below was computed by the library and the experiment. The voice number counts from bass to top.

| Move | Voice raised | Pitches in MIDI units | Recognised symbol |
|---:|---:|---|---|
| 0 | — | 48 55 62 69 | C⟨5⟩ |
| 1 | 4 | 48 55 62 70 | C⟨5 ♯4⟩ |
| 2 | 2 | 48 56 62 70 | C⟨5 ♯2 ♯4⟩ |
| 3 | 3 | 48 56 63 70 | C⟨5 ♯2 ♯3 ♯4⟩ |
| 4 | 4 | 48 56 63 71 | C⟨5 ♯2 ♯3 ♯♯4⟩ |
| 5 | 3 | 48 56 64 71 | C⟨5 ♯2 ♯♯3 ♯♯4⟩ |
| 6 | 3 | 48 56 65 71 | B⟨5 ♭2 ♭3⟩/C |
| 7 | 3 | 48 56 66 71 | B⟨5 ♭3⟩/C |
| 8 | 1 | 49 56 66 71 | B⟨5⟩/C♯ |
| 9 | 4 | 49 56 66 72 | C⟨5 ♭2 ♭3 ♭4⟩/D♭ |
| 10 | 2 | 49 57 66 72 | C⟨5 ♭2 ♭3⟩/D♭ |
| 11 | 3 | 49 57 67 72 | C⟨5 ♭3⟩/D♭ |
| 12 | 1 | 50 57 67 72 | C⟨5⟩/D |

The displacement is $(2,2,5,3)$. Its one-norm is 12, a lower bound for any walk between these registered endpoints using unit moves. This walk attains it. As an ordinary base-space path from the vertex to itself the shortest distance would be zero. The inversion requirement is essential.

Repeat the **base vertices**. Which instrumental line moves changes on successive laps. The four verified returns are

| Lap | MIDI | Sounding pitches | OTH |
|---:|---|---|---|
| 0 | 48 55 62 69 | C3 G3 D4 A4 | C⟨5⟩ |
| 1 | 50 57 67 72 | D3 A3 G4 C5 | C⟨5⟩/D |
| 2 | 55 60 69 74 | G3 C4 A4 D5 | C⟨5⟩/G |
| 3 | 57 62 72 79 | A3 D4 C5 G5 | C⟨5⟩/A |
| 4 | 60 67 74 81 | C4 G4 D5 A5 | C⟨5⟩ +8va |

## Holonomy and the choice of a reference

A closed walk acts on the fibre above its starting vertex. That action is its holonomy. Every edge is reversible and commutes with $t_1$. A permutation commuting with a four-cycle is determined by where it sends one element, because the other three are its successive images under the cycle. Thus every closed walk acts by a rotation. The first lap realises one generator. Consequently on the selected **quintal** cycle modulo uniform octaves,

$$
\boxed{\operatorname{Hol}(P)\cong C_4}.
$$

This conclusion is stronger than finding one interesting progression and more specific than a statement about every possible way to voice four pitches.

A further deduction gives a way to read the answer from the score. Sum the signed semitone changes around a closed base walk. Returning to the original set makes this sum divisible by 12. If the endpoint is $t_1^k(v)$ plus $m$ global octaves, its total pitch change is $12k+48m$. Thus in successor coordinates

$$
k\equiv \frac{\sum \text{signed semitone moves}}{12}\pmod4.
$$

The example has twelve upward moves. A reversed lap has twelve downward moves. A loop of fewer than twelve unit moves cannot have nonzero rotation. This formula follows from the selected-family and octave assumptions above.

Choose a local zero $s_x$ at every vertex. Write $P_{xy}(s_x)=t_1^{a_{xy}}s_y$. Under $s'_x=t_1^{h_x}s_x$ we obtain

$$
a'_{xy}=a_{xy}+h_x-h_y\pmod4.
$$

Intermediate terms cancel on a closed walk. A choice of alternate local generator can change the edge labels and still leave the measured return unchanged. This is the discrete gauge freedom in the construction. It gives the composer a concrete question about what survives relabelling.

## Topology and category theory

Regard the graph alone as a one-dimensional cell complex. Its first Betti number is $600-228+1=373$. A spanning tree takes 227 edges. Each remaining edge closes a fundamental cycle. This gives a basis for cycle calculations, not a count of all loops, all shortest paths or distinct holonomies.

A next experiment could choose tree-relative zeros, evaluate the 373 cycle offsets and compare each with the signed-movement formula. A square of two independent, commuting moves is a candidate face. Decide which faces have musical meaning before passing to a filled complex. A graph loop with nontrivial holonomy alone makes no claim of local curvature. Imposing a face relation requires checking transport around its boundary before assuming that transport descends to the quotient.

There is also a compact categorical description. Use vertices as objects and walks modulo immediate backtracking as arrows. Edge reversal supplies inverses. Send each vertex to its selected finite fibre and each path to the composite of its transports. Empty paths give identities, concatenation gives composition, and reversal gives inverse bijections. This defines a functor from the graph's fundamental groupoid to finite sets and bijections. It is a way of organising the result. No category-theory package is required to run the example.

[Musical materials and replay instructions](four-returns/README.md) · [Related Rust libraries](05-rust-library-survey.md)
