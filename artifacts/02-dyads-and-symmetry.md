# 2 · The two dyads hiding in a four-note chord

[The Algebra and Geometry of Harmony](README.md) · Preliminary research · 21 December 2026

Duncan McGreggor's roughly seven-minute woodwind sextet movement was anchored by **[E, B]** and **[C, G]**, two fifths that could be heard as separate harmonic objects. The sound suggested an expanse of suspensions. The practical decision was to finish composing and return to the mathematics afterwards. This is the question it left us with. How much of a four-note OTH chord survives if we think of it as two dyads?

The answer has two parts. The formal order of every existing OTH chord is governed by a pairing. Independently borrowed dyads can also carry the composer outside the 228 sets. Both observations matter.

## What counts as the same chord?

The working hierarchy starts with a composer's particular root-first stack, followed by its scalar inversions, the open dual, then inversions of that dual. Other orderings are available as artistic licence. This is a convention for identity and a hypothesis about hearing. Even inversions within one cycle can have different perceptual distances from the original. The group calculation below assigns no perceptual ranking.

Write C G D A as $a\,b\mid c\,d$. The bar marks the boundary between the lower and upper dyads. Here are all the orders, paired by sounding bass, with register suppressed.

| Bass | Quintal | Quartal | Symbol pair |
|---|---|---|---|
| C | C G ∣ D A | C G ∣ A D | C⟨5⟩ and A⟨4⟩/C |
| D | D A ∣ G C | D A ∣ C G | C⟨5⟩/D and A⟨4⟩/D |
| G | G C ∣ A D | G C ∣ D A | C⟨5⟩/G and A⟨4⟩/G |
| A | A D ∣ C G | A D ∣ G C | C⟨5⟩/A and A⟨4⟩ |

Every entry has the partition $\{\{C,G\},\{D,A\}\}$. The dyads may exchange places and either may reverse. Pick a bass and its partner is already forced. The remaining choice is which way up to put the upper pair. This explains the two different OTH realisations of each [jazz symbol](01-naming-the-stack.md#jazz-projection).

## Why it works for altered chords too

**Claim.** For a legal four-class OTH set, put the four distinct classes in circular chromatic order $u,v,w,x$. Pair opposite **ranks** $\{\{u,w\},\{v,x\}\}$. Exactly the orders that keep those two pairs in adjacent slots 1–2 and 3–4 pass octave-free identification. Opposite ranks need not be six semitones apart.

**Proof.** Translate a generating fifths root to zero and write its intervals as $a,b,c\in\{6,7,8\}$. Distinctness rules out adjacent sixes and three eights. Hence the four stack classes in generating order are

$$
0,\quad a,\quad a+b-12,\quad a+b+c-12.
$$

They satisfy

$$
0<a+b-12<a<a+b+c-12<12.
$$

Indeed $a+b$ and $b+c$ exceed 12, $b<12$, and the total is less than 24. The stack visits cyclic ranks **0, 2, 1, 3**. Its first two and last two members are exactly the opposite pairs. Changing the cut on the circle leaves this partition unchanged. A second valid generator therefore agrees on the pairing.

One scalar successor adds one to every rank modulo four. One predecessor subtracts one. Both preserve opposition. The reversed stack is the open dual and also preserves the partition. The four quintal patterns are 0213, 1320, 2031, 3102. The dual starts at 3120 and its predecessor cycle continues 2013, 1302, 0231. These eight patterns are distinct. Two choices for which dyad comes first and two orientations for each give $2\times2\times2=8$ possibilities. We have exhibited them all. ∎

This argument concerns pitch-class orders, with arbitrary uniform octave displacement ignored. To recognise an actual performance the [spacing check](01-naming-the-stack.md#natural-scales-and-identification) still matters.

## The remainder and its group

The symmetric group $S_4$ acts on the three partitions of four labelled elements into unordered pairs. The stabiliser of $\{\{a,b\},\{c,d\}\}$ is

$$
H=(S_2\times S_2)\rtimes S_2
  \cong S_2\wr S_2\cong D_4,\qquad |H|=8.
$$

The first two factors flip the two pairs independently. The last swaps the two pairs and conjugates one flip into the other. Here $D_4$ means the eight symmetries of a square, sometimes written $D_8$ when the subscript is the order. Draw the notes around a square in **chord-scale** order. The two dyads form its diagonals.

In labels $1,2,3,4$ taken from the stack, use the relabellings $\rho=(1\,3\,2\,4)$ and $\sigma=(3\,4)$. Then $\rho^4=\sigma^2=e$ and $\sigma\rho\sigma=\rho^{-1}$. The first relabelling follows the scale. The second fixes the first pair pointwise and flips the second. Their orbit of the reference word gives the eight orders.

**A subtlety about actions.** Reversing the positions of a word commutes with applying the same pitch substitution to each letter. Those two operations, used literally on every word, would give a commuting action. The dihedral statement is about the stabiliser acting by permutations of the four labels. One must specify the action before asserting a group presentation. The transport group in [Four Returns](04-transport-and-holonomy.md) is cyclic and has a different job.

Orbit–stabiliser gives $[S_4:H]=3$. Each of the three pairings accounts for eight orders. For the C example, write the following two rows together with the eight above to obtain all $24$.

| Other partition | All eight orders outside the formal cycle |
|---|---|
| CD ∣ GA | CDGA, CDAG, DCGA, DCAG, GACD, GADC, AGCD, AGDC |
| CA ∣ GD | CAGD, CADG, ACGD, ACDG, GDCA, GDAC, DGCA, DGAC |

Thus $4!-8=16$ remaining orders, or two thirds. These are two other cosets after choosing a reference ordering. $H$ is not normal in $S_4$, so the three pairings form a homogeneous space. They do **not** inherit a quotient group law from $S_4$. The action on pairings gives $S_4\to S_3$ with kernel the Klein four-group of identity and the three double transpositions.

## Do alternative roots introduce new orders?

The [finite probe](check-harmony.rs) counts 204 sets with one fifths stack, 24 with two. The exceptional sets occur in Q676 (6), Q686 (6) and Q688 (12). These are the two cases distinguished by the library's fibre verification. A dual exists for each stack. The count balances in two different ways.

| What is counted | Number |
|---|---:|
| Sets | 204 + 24 = 228 |
| Generators per family, summed over sets | 204 + 2 × 24 = 252 |
| Generated family/root/bass descriptions at default spellings | 252 × 2 × 4 = 2,016 |
| Distinct admitted orders | 228 × 8 = 1,824 |
| Remaining orders within legal sets | 228 × 16 = 3,648 |

The surplus of 192 descriptions is exactly $24\times8$. The pairing survives generator ambiguity. We enumerated 5,472 orders and compared a direct opposite-rank test with `OthSymbol::from_pitch_order` on each. Every answer agreed. The probe also reconstructed the order of every accepted voicing. This check is separate from the proof and the library's own exhaustive tests.

## The sextet is a useful boundary case

Transpose the first fifth to [C,G]. Place the second fifth at root distance $k$ above C. Exchanging the two fifths and transposing reduces $k$ to 0 through 6. The following is the complete survey for *two unaltered ascending perfect fifths* in twelve-tone pitch-class space.

| $k$ | Second fifth | Union in numbers | Fifths generators | Consequence |
|---:|---|---|---:|---|
| 0 | C G | 0, 7 | 0 | Identical dyads |
| 1 | D♭ A♭ | 0, 1, 7, 8 | 1 | `<7,6,7>` |
| 2 | D A | 0, 2, 7, 9 | 1 | `<7,7,7>` |
| 3 | E♭ B♭ | 0, 3, 7, 10 | 1 | `<7,8,7>` |
| 4 | E B | 0, 4, 7, 11 | 0 | The sextet's Cmaj7 collection |
| 5 | F C | 0, 5, 7 | 0 | Shared C |
| 6 | F♯ C♯ | 0, 1, 6, 7 | 2 | Legal set, formal partners are the two tritones |

For $k=4$, C G E B would have gaps 7, 9, 7. Even reordering cannot rescue it. List the allowed **directed** fifths steps of 6, 7 or 8 semitones. C can go only to G, and G has no successor. E can go to B or C. B can go only to G. Thus G must finish the stack, yet C and B both need to be immediately before G. The complementary fourths case follows by reversal. Both fifths can be borrowed from OTH independently. Their combination can be both a perfectly familiar major seventh and an example of harmonic thinking in pairs. The score would be needed to tell how long the four pitches actually coincide or how the listener groups them.

For $k=6$, the stack C F♯ C♯ G has gaps 6, 7, 6. The union admits a stack, yet the input pair partition is different from the stack's. So **set membership** and **preservation of the composer's chosen dyads** are separately testable questions.

A concrete next experiment is to sustain C–G and let D♭–A♭, D–A, E♭–B♭, E–B pass above it. The upper pair moves rigidly by semitone. The last step crosses the formal boundary. Can a listener hear that crossing, and what effect does splitting the pairs between instruments have? Compare a second rendering with the same sounding pitches redistributed between players. These are proposed listening experiments. Neither the formal proof nor the anecdote establishes psychological primacy.

The historical path matters here. Quartal and quintal writing came first, then an attempted four-note Neo-Riemannian Tonnetz, multi-octave inversions, natural scales, and work with independently borrowed dyads. Cohn's transformational approach and Tymoczko's geometric approach motivated different parts of the enquiry. The finite model used for this study is the [0.7.2 source](https://github.com/music-comp/mt-rs/tree/0.7.2/crates/mt/src), without importing older OTH specifications.
