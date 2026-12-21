# 1 · Naming the stack

[The Algebra and Geometry of Harmony](README.md) · Preliminary research · 21 December 2026

Play C3 G3 D4 A4. Lower just the A by one octave, letting it fall between G3 and D4. The second chord has the same bass, pitch classes and conventional lead-sheet name. A player who reads **C⟨5⟩** followed by **A⟨4⟩/C** can recover precisely that change given the register of the bass. A player who reads **D7sus4/C** twice has a choice to make.

That distinction motivated a naming system for harmonic changes in a score. The older label `<7,7,7>` is useful for interval structure. It leaves the generating root and inversion unspecified. The new name preserves the composer's choice of stack.

## Three orders to keep separate

| Question | C⟨5⟩/D | Data |
|---|---|---|
| How was the harmony generated? | C G D A | An ordered stack |
| What is its chord scale? | C D G A, cyclic steps 2, 5, 2, 3 | A sorted pitch-class set with a cyclic successor |
| What sounds from bottom to top? | D3 A3 G4 C5 | A physical voicing |

**Teach the stack first.** The 3 of ♭3 counts to the third member of the generating stack. In C⟨5⟩ that member is D. The sign lowers D to D♭. Placing the alteration *inside* the brackets makes its scope visible and avoids the traditional reading of a lowered third above C. The slash *outside* the brackets names the sounding bass. This distinction survives changes of mode, register and bass.

## Coordinates

Use pitch classes in $\mathbb Z/12\mathbb Z$, C = 0. Let $r$ be the generating root, $i=1,2,3,4$ the member index, $g=7$ for ⟨5⟩ or $g=5$ for ⟨4⟩, and $\delta_i$ the signed semitone displacement from the perfect stack. Fix $\delta_1=0$ since the root is explicit.

$$
\boxed{p_i = r + (i-1)g + \delta_i \pmod{12}}
$$

For the actual open stack use integer pitches $P_i=R+(i-1)g+\delta_i$ with $R$ a registered root. This lift distinguishes a fifth above from a fourth below. The adjacent upward gaps $a_i$ and the inverse conversion are

$$
a_i=g+\delta_{i+1}-\delta_i,\qquad
\delta_i=\sum_{j=1}^{i-1}(a_j-g).
$$

In particular, moving an interior member up one widens the preceding interval and narrows the following one. Moving a whole upper dyad preserves its internal interval. This is why writing one alteration per changed **member** carries different information from altering one **gap**.

| C-based generator | Displacements | Pitches in stack order | Gaps |
|---|---|---|---|
| C⟨5⟩ | 0, 0, 0, 0 | C G D A | `<7,7,7>` |
| C⟨5 ♭3⟩ | 0, 0, −1, 0 | C G D♭ A | `<7,6,8>` |
| C⟨5 ♭3 ♭4⟩ | 0, 0, −1, −1 | C G D♭ A♭ | `<7,6,7>` |
| C⟨5 ♯2 ♯♯3 ♯♯4⟩ | 0, 1, 2, 2 | C G♯ D𝄪 A𝄪 | `<8,8,7>` |
| C⟨4⟩ | 0, 0, 0, 0 | C F B♭ E♭ | `<5,5,5>` |

Only the open stack has to satisfy the gap rule. For fifths each raw gap must be in $\{6,7,8\}$ and for fourths in $\{4,5,6\}$. All four pitch classes must be distinct. For example, `<6,6,7>` revisits the first class. Reducing an illegal raw gap by an octave before validating it would silently change the recipe. A legitimate inversion can have gaps outside the generating range.

Of $3^3=27$ candidate fifths recipes per root, five contain consecutive sixes and one more, (8,8,8), closes after 24 semitones. These exhaust the repeats. That leaves $21\times12=252$ ordered generators. Duality gives as many fourths generators. The [dyad study](02-dyads-and-symmetry.md) explains how they collapse to 228 sets.

## Writing, reading and keeping a spelling

The ASCII exchange form is `C<5 b3 b4>/Ab`. Display it as **C⟨5 ♭3 ♭4⟩/A♭**. Members 2, 3 and 4 may each occur once, with a single or double sharp or flat. Omit zero displacements. Print changes in ascending member order. The slash must denote a member and is omitted when the bass sounds the generating root. `C<5>/F` cannot select an inversion. `C<5 b3 b3>` repeats a member. `C<5 ##2>` fails the step test.

The root spelling anchors the written letters. Advance four letter positions per fifth or three per fourth, wrapping through seven letters, then apply the accidental needed for the sounding pitch. An explicitly written enharmonic root can carry a different intention from a pitch class supplied as a number. The numeric construction defaults to sharp roots. MIDI has no spelling information.

### Same root or same pitches?

Starting on C, a stack of *fourths* gives C F B♭ E♭. The **same-set dual** of C G D A starts on **A**. Reverse the traversal, change family, and complement each reversed upward gap.

$$
(p_1,p_2,p_3,p_4)^\vee=(p_4,p_3,p_2,p_1),\quad
(a,b,c)^\vee=(12-c,12-b,12-a).
$$

The dual root is $p_4$, the new step is $12-g$, and $\delta_i^\vee=\delta_{5-i}-\delta_4$. Applying the operation twice restores the original. Thus C⟨5 ♭3 ♭4⟩ has open dual A♭⟨4 ♯3 ♯4⟩. Reversing only the interval triple misses the complement. The slash of a performed voicing is a separate choice after constructing the dual.

## How inversion works

For each physical voice, find its pitch class in the sorted four-note chord scale. Move each voice up to the next occurrence of its successor for fifths, down to the preceding occurrence of its predecessor for fourths. Use wraparound. This is the multi-octave scalar inversion associated with Tymoczko. The perfect-stack example has successor distances C→D = 2, D→G = 5, G→A = 2, A→C = 3. In the **played order** C G D A these increments are 2, 2, 5, 3.

For a prescribed bass $b$, let $d(x)=(x-r)\bmod12$ for fifths or $(r-x)\bmod12$ for fourths. The zero-based inversion number is the count of members $x$ with $d(x)<d(b)$. One of each pitch class occurs, so this determines a unique position *for the chosen generator*. Shift all four voices together by octaves to put the bass in the requested register. The MIDI implementation checks 0 through 127.

| Fifths | Inv. | Sounding pitches | Fourths | Inv. | Sounding pitches |
|---|---:|---|---|---:|---|
| C⟨5⟩ | 0 | C3 G3 D4 A4 | A⟨4⟩/C | 3 | C3 G3 A3 D4 |
| C⟨5⟩/D | 1 | D3 A3 G4 C5 | A⟨4⟩/D | 2 | D3 A3 C4 G4 |
| C⟨5⟩/G | 2 | G3 C4 A4 D5 | A⟨4⟩/G | 1 | G3 C4 D4 A4 |
| C⟨5⟩/A | 3 | A3 D4 C5 G5 | A⟨4⟩ | 0 | A3 D4 G4 C5 |

Read down the fifths column and up the fourths column. Each row places the bass in octave 3 to facilitate comparison. Horizontally the lower dyad stays put and the highest pitch descends an octave, reordering the upper pair. [Listen to the four fifths returns](four-returns/README.md).

## Jazz projection

Take the perfect fifths set $r+\{0,7,2,9\}$. Measured from $j=r+2$ the offsets sort to $\{0,5,7,10\}$, the root, suspended fourth, perfect fifth and minor seventh. For the perfect fourths set $s+\{0,5,10,3\}$ the same calculation gives $j=s+5$. In open position the formulas are

$$
\boxed{r\langle5\rangle \longrightarrow (r+2)\text{7sus4}/r}
\qquad
\boxed{s\langle4\rangle \longrightarrow (s+5)\text{7sus4}/s}.
$$

Additions here are chromatic semitones modulo 12. For **any** inversion, replace the denominator by the actual bass $b$ and omit the slash if $b=j$. A dual pair has $s=r+9$, so $s+5\equiv r+2$. Both perspectives select exactly the same suspended harmony at the same bass. C⟨4⟩ alone gives F7sus4/C. A⟨4⟩ gives D7sus4/A.

Three readings are supported in the composer's preference order. The middle column of alternatives makes the sounding bass the jazz root. The last preserves the written generator.

| OTH | Suspended (default) | Bass as root | Preserve stack root |
|---|---|---|---|
| C⟨5⟩ | D7sus4/C | C6/9(no3) | C6/9(no3) |
| C⟨5⟩/D | D7sus4 | D7sus4 | C6/9(no3)/D |
| C⟨5⟩/G | D7sus4/G | Gsus4(add9) | C6/9(no3)/G |
| C⟨5⟩/A | D7sus4/A | Am7(add11,no5) | C6/9(no3)/A |
| A⟨4⟩/C | D7sus4/C | C6/9(no3) | Am7(add11,no5)/C |
| A⟨4⟩/D | D7sus4 | D7sus4 | Am7(add11,no5)/D |
| A⟨4⟩/G | D7sus4/G | Gsus4(add9) | Am7(add11,no5)/G |
| A⟨4⟩ | D7sus4/A | Am7(add11,no5) | Am7(add11,no5) |

These readings follow directly from the offsets measured from members 1, 3, 2 and 4 of the perfect fifths stack respectively in bass order C, D, G, A. They yield (0,2,7,9), (0,5,7,10), (0,2,5,7) and (0,3,5,10). The suspension is a structural sonority. A composer can move from suspension to suspension indefinitely without implying a promised resolution.

For **altered stacks**, try all four member roots. Subtract each root modulo twelve, sort and look up the three nonzero offsets in the [76-entry vocabulary](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/oth/jazz.rs). Prefer `7sus4`, then the shortest exact suffix in bytes, then earliest stack member. In the other two styles fix the root first. This is an editorial choice among exact readings. It does not infer tonal function. For C⟨5 ♭3 ♭4⟩/A♭ the three outputs are `Dbmaj7(#11,no3)/Ab`, `Abmaj7(add11,no5)` and `C5(addb9,addb13)/Ab`. ASCII accidentals are deliberate. In `C6/9(no3)/G` only the last slash introduces a bass.

The jazz map forgets generating order, perspective, register and upper-voice spacing. Its inverse is a search for candidates. Even exact MIDI can lose the generator. For example C⟨5 ♭2 ♯4⟩/D and D⟨5 ♯2 ♯♯3 ♯4⟩ both realise D3 A♯3 F♯4 C5. The literal open stack wins recognition, followed by the library's selected stack and its dual. Preserve the source symbol for editorial round trips.

## Natural scales and identification

Continue a pure generator to seven distinct classes, then sort from its starting note. The diatonic parent is a useful colour, and the key of a whole composition still depends on context.

| Generator | Seven notes in generation order | Mode | Ionian parent |
|---|---|---|---|
| C⟨5⟩ | C G D A E B F♯ | C Lydian | G major |
| C⟨4⟩ | C F B♭ E♭ A♭ D♭ G♭ | C Locrian | D♭ major |
| A⟨4⟩ | A D G C F B♭ E♭ | A Locrian | B♭ major |

The parent tonic is $r+7$ for pure fifths and $s+1$ for pure fourths. Inversions inherit the generating perspective. The dual perspectives on the *same four pitches* can suggest different seven-note collections. For alterations the natural extension rule remains open. The library lists matching transposed parents in its vocabulary without ranking. C G D♭ A♭ fits A♭ major and F harmonic minor.

```sh
mt oth name 'C<5 b3 b4>/Ab'
mt oth name --midi 55,60,62,69
mt oth identify D3 A3 G4 C5
mt oth identify D3 A3 C4 G4
mt oth identify D A G C
mt oth identify --midi 50,57,67,72
mt oth identify C G Db Ab
```

Supply four voices from bass to top. With no octaves the order is checked and spacing remains unverified. With all octaves or MIDI the formal spacing is checked. D3 A3 G5 C6 has the right order and the wrong spacing. Mixing octave conventions loses the input contract.

**Source trail.** The [stack](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/quintal/stack.rs), [name](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/oth/mod.rs), [recogniser](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/src/oth/identify.rs) and [tests with an independent jazz reader](https://github.com/music-comp/mt-rs/blob/0.7.2/crates/mt/tests/oth/mod.rs) define the 0.7.2 behaviour. Naming shipped in 0.7.1 and identification in 0.7.2. The [replay](README.md#reproduce-the-results) checks all 96 pure generator/bass choices across both families and all 2,016 generated symbols.
