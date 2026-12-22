# 2 · The two dyads hiding in a four-note chord

[The Algebra and Geometry of Harmony](README.md) · Preliminary research · 21 December 2026

Duncan McGreggor's roughly seven-minute woodwind sextet movement was anchored by **[E, B]** and **[C, G]**, two fifths that could be heard as separate harmonic objects. The sound suggested an expanse of suspensions. The practical decision was to finish composing and return to the mathematics afterwards. This is the question it left us with. How much of a four-note OTH chord survives if we think of it as two dyads?

The answer has two parts. The formal order of every existing OTH chord is governed by a pairing. Independently borrowed dyads can also carry the composer outside the 228 sets. Both observations matter. A snag while annotating bar 38 of the first movement gives us a way to turn the question around. If we start with the two dyads we can hear, which chords could have supplied them?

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

## What happened at bar 38?

While labelling the first movement of the woodwind sextet, Duncan expected to meet the independently borrowed dyads in the third. The opening was easy to name, C⟨5⟩. Just before bar 38 the annotation reads G⟨4 ♭3 ♭4⟩/C, sounding C G ∣ A E. At the cursor the four notes were G C ∣ B E. The 0.7.2 command `mt oth identify G C B E` stopped with “not a formal OTH ordering of these four pitches”.

Look at what survives across the bar line. The first pair turns over. The second keeps E and exchanges A for B. Now turn both pairs over on paper. There are the two fifths from the sextet, C G and E B. We have met the $k=4$ case in the music, with **two fourths** under our fingers. How could we write that in the small space above a bar? And could the name tell us how we got there?

Write **`G[4]|B[4]`**. Square brackets stop the stack after two members. The bar keeps the two units apart in low-to-high voice order. `C[5]|E[5]` uses the same two unordered pairs, with both orientations reversed. The corresponding lead-sheet symbols are Cmaj7/G and Cmaj7. The square brackets tell the players which notes belong together. As with a complete stack, an alteration addresses a member. `C[4 ♯2]` gives C F♯ and `C[5 ♭2]` gives C G♭.

### The two notes we do not hear

Start with the opening stack. Write a second pure stack beginning on its third member.

```text
C⟨5⟩    C G | D A
D⟨5⟩          D A | E B
         C G       E B
```

Set aside D A, the pair common to both. Read the remaining pairs as fourths. The open duals make the order particularly easy to see. A⟨4⟩ sounds A D **G C** and B⟨4⟩ sounds **B E** A D. In an analysis we could write `A⟨4⟩[34] | B⟨4⟩[12]`, where the digits select stack positions. That longer expression proposes a derivation. The short label commits us only to what sounds.

At the level of sets this is *symmetric difference*. Each of the two common pitches occurs twice and drops out.

$$
\{C,G,D,A\}\mathbin{\triangle}\{D,A,E,B\}=\{C,G,E,B\}.
$$

There is a catch. The set operation forgets the pairing, orientation and bass. To recover a possible borrowing we require the common notes to be partners in **both** chords. Otherwise we might cut across the very units we set out to study.

### Make the dyads the vertices

Draw one point for each unordered dyad that occurs as a formal pair. For every legal set, join its two opposite-rank pairs. Each edge recovers its four pitches by union, and the pairing theorem gives exactly one edge per set. Thus the 228 points of the OTH voice-leading graph become **228 edges** in this graph. Incidence here means sharing a whole dyad. Whether that can describe a particular one-semitone move is a separate question.

The [finite check](check-harmony.rs) builds the graph directly from the sorted sets. An interval class is the shorter distance round the chromatic circle.

| Interval class | Dyads | Partners per dyad |
|---:|---:|---:|
| 4 | 12 | 13 |
| 5 | 12 | 16 |
| 6 | 6 | 18 |

The sum of degrees is $12(13)+12(16)+6(18)=456$, twice the number of edges. For a second count, each pitch belongs to five dyads. Of $\binom{30}{2}$ choices, $12\binom{5}{2}$ share a pitch. That leaves 315 disjoint pairs. Of these, 228 give the formal pairing, 48 give a different pairing of a legal set, and 39 take us outside the 228 sets. Each choice still has eight ways to order the two units. That gives $87\times8=696$ additional orders to name while leaving the formal chord rule intact.

Now let $X=\{C,G\}$ and $Y=\{E,B\}$. Each has sixteen neighbours. A two-edge walk $X-H-Y$ gives two parent chords $X\cup H$ and $H\cup Y$. Intersect the two neighbourhoods and **seven** possible middle dyads remain. Here is one quintal ordering of each parent, with pitch classes written using sharps for comparison.

| Shared $H$ | Parent with C G | Parent with E B |
|---|---|---|
| **D A** | **C G D A** | **D A E B** |
| C♯ G♯ | C G C♯ G♯ | C♯ G♯ E B |
| C♯ A | C G C♯ A | C♯ A E B |
| D G♯ | C G D G♯ | D G♯ E B |
| D A♯ | C G D A♯ | D A♯ E B |
| D♯ A | C G D♯ A | D♯ A E B |
| D♯ A♯ | C G D♯ A♯ | D♯ A♯ E B |

Only D A gives two pure stacks. This makes the opening harmony a particularly economical possible source. The calculation cannot tell us what the composer had in mind. Independent borrowing also permits parents that share no dyad at all.

### Two hexagons and a major seventh

Keep just the pure edges and their endpoints. Label a fifth $d_r=\{r,r+7\}$ with arithmetic modulo twelve. The open fifths stack on $r$ is $d_r\mid d_{r+2}$. Moving along an edge adds or subtracts two. Even and odd roots never meet, and six steps in one direction bring us home. The twelve pure chords form **two disjoint hexagons**. Read each row cyclically.

```text
C–G    D–A    E–B    F♯–C♯   G♯–D♯   B♭–F
D♭–A♭  E♭–B♭  F–C    G–D     A–E     B–F♯
```

Bar 38 joins the first and third points of the first hexagon. Every short diagonal has the same consequence. Its endpoints give

$$
d_r\cup d_{r+4}=\{r,r+4,r+7,r+11\},
$$

a major seventh on $r$. A student can play the edge, then the diagonal, by keeping C G and moving D A up a whole tone to E B. Reverse each pair and listen again. Does the connection to the opening persist when the bass becomes G?

### The last chord belongs to both descriptions

Duncan's next test was the ending of the piece, C G ∣ B F♯. He heard a strikingly familiar sense of triadic resolution. This time the two fifths, `C[5]|B[5]`, are already formal partners. Their roots differ by one semitone around the circle. The stack B F♯ C G has steps 7, 6, 7. Its dual G C F♯ B, taken to the second inversion, gives **G⟨4 ♯3 ♯4⟩/C**. The same symbol appears earlier in the first movement.

The lead-sheet reading is **Cmaj7(#11,no3)**. C, G and B remain from the collection at bar 38. E has given way to F♯. The third is absent, yet the composer hears resolution. Which part of that impression comes from the bass, which from the approach, and which from the return of a familiar voicing? These are comparisons between points in the piece. We have no reason to assume the chords occur consecutively.

The two vertices lie on different pure hexagons. They have **eleven** common neighbours in the full graph, four giving one pure parent and none giving two. Two walks bring back harmonies we have already met.

| Shared pair | Parent supplying C G | Parent supplying B F♯ |
|---|---|---|
| D A | C G ∣ D A (the opening) | B F♯ ∣ D A |
| A E | C G ∣ A E (just before bar 38) | A E ∣ B F♯ |

Try a small experiment. Keep C G in place and move the entire upper fifth up a semitone at a time.

```text
C G | A  E     G⟨4 ♭3 ♭4⟩/C     C6
C G | B♭ F     G⟨4⟩/C           C7sus4
C G | B  F♯    G⟨4 ♯3 ♯4⟩/C     Cmaj7(#11,no3)
```

The pure stack sits exactly halfway between the two altered ones. This is a proposed listening comparison. The middle row makes no claim about the score.

## Resolution through completion of the generating stack?

Duncan had finished composing before we asked this question. He had deliberately set the mathematics aside to follow his ear. It was the practical business of naming the chords afterwards that put the opening, bar 38 and the ending on the same page.

Continue the opening C⟨5⟩ in perfect fifths until we have seven notes. These are the notes of C Lydian, numbered here in the order in which the stack generates them. The second member is G.

```text
Position    1   2   3   4   5   6   7
Pitch       C   G   D   A   E   B   F♯
```

For a moment, let each dyad turn either way up. Write its two members in stack order so that we can compare the pairs across the movement. At bar 38 the sounding order is still G C ∣ B E.

| Harmony | Lower dyad | Upper dyad | Stack positions |
|---|---|---|---|
| Opening | C G | D A | 12 ∣ 34 |
| Just before bar 38 | C G | A E | 12 ∣ 45 |
| Bar 38 | C G | E B | 12 ∣ 56 |
| Ending | C G | B F♯ | 12 ∣ 67 |

Put a finger on C G and slide a second pair of fingers along the written stack. Of the six consecutive pairs, 12 is already occupied and 23 shares G with it. That leaves exactly **34, 45, 56 and 67**. All four occur in the music. At the end, the players sound the **first two and last two members** of the seven-note stack together.

There are two observations here. Taken together, the four examples exhaust the available consecutive pairs disjoint from C G. The closing chord itself spans the two ends of the stack. The table gathers selected moments from the movement. We have already met G⟨4 ♯3 ♯4⟩/C earlier, so the final bar can bring back a familiar sonority. What makes it sound like an arrival *there*?

**Working hypothesis.** Once the music has established C G as a recurring pair and made the succession of fifths audible, hearing B F♯ against C G may give a listener a sense of having reached the far end of that succession. Completion of the generating stack could contribute to the feeling of resolution Duncan describes, even with the third absent from the closing chord. The seven-note boundary matters to this conjecture. Fifths can continue past F♯. What in the music gives a listener reason to stop counting at seven?

### A way to listen for completion

Play two short phrases over the same C G. Read the numbers as upper dyads from the table, with each pair voiced as a fifth.

```text
A     34   45   34   56   67
B     34   56   34   56   67
```

Only the second event changes. Both phrases use the same pitches, begin alike and end with the same three voicings. In B we still hear A in D A and E in E B, but we never hear **A E as a unit**. Only A visits all four pairs.

Keep the register, instruments, rhythm and dynamics fixed. Vary which phrase comes first and ask listeners how settled each ending feels before showing them the table. A consistent preference for A would warrant further trials varying repetition and the approach to the ending. A preference for neither would give us reason to ask how much of the effect in the sextet depends on its particular voicing, orchestration and history of returns. The composition suggested the hypothesis. These listening trials remain to be done.

## A listening experiment

A concrete next experiment is to sustain C–G and let D♭–A♭, D–A, E♭–B♭, E–B pass above it. The upper pair moves rigidly by semitone. The last step crosses the formal boundary. Can a listener hear that crossing, and what effect does splitting the pairs between instruments have? Compare a second rendering with the same sounding pitches redistributed between players. These are proposed listening experiments. Neither the formal proof nor the anecdote establishes psychological primacy.

The historical path matters here. Quartal and quintal writing came first, then an attempted four-note Neo-Riemannian Tonnetz, multi-octave inversions, natural scales, and work with independently borrowed dyads. Cohn's transformational approach and Tymoczko's geometric approach motivated different parts of the enquiry. The finite model used for this study is the [0.7.2 source](https://github.com/music-comp/mt-rs/tree/0.7.2/crates/mt/src), without importing older OTH specifications.
