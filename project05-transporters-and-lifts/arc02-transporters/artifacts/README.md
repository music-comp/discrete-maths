# Eight Ways Across

[Play the MIDI](Eight-Ways-Across.mid) · [Score generator](../slice01-transporters/artifacts/score.rs) · [Mathematical check](../slice01-transporters/artifacts/eight.rs) · [Replay](../slice01-transporters/artifacts/README.md)

Two pairs of strings sit opposite one another. Each has a cello and a viola. The first cello begins on C3 and the first viola answers on G3. Across the room the other two answer on D4 and A4.

The middle eight bars all have **C–D and G–A**. Try following just the first entry in each pair. You can hear the players trade which note begins their dyad. Halfway through, the pairs trade the dyads themselves.

| Bar | First pair | Second pair | Change |
|---|---|---|---|
| 1 | C G | D A | Opening fifths |
| 2 | C D | G A | Cross the inner voices |
| 3 | D C | G A | Turn C–D around |
| 4 | D C | A G | Turn G–A around |
| 5 | C D | A G | Turn D–C around |
| 6 | A G | C D | Exchange the two dyads |
| 7 | A G | D C | Turn C–D around |
| 8 | G A | D C | Turn A–G around |
| 9 | G A | C D | Turn D–C around |
| 10–11 | A D | G C | Reverse the opening and sustain |

Eight choices follow from three binary decisions. Which pair takes C–D? Which member of C–D leads? Which member of G–A leads? The score orders the eight results by a three-bit reflected Gray code so just one decision changes between successive variations. The library returns them in group order. The musical order is a separate choice.

## What the players demonstrate

Label C G D A as slots 0 1 2 3. There are three partitions into unordered pairs. The 24 slot permutations induce six maps of those partitions. For the move from the opening pairing to the crossed one, exactly two induced maps work. Each represents four different slot permutations. Keeping only one witness loses seven of the eight bars. Even retaining one representative per induced map loses six.

The last bar of attacks changes perspective. On pitch classes the identity T₀ and inversion I₉ both preserve {0,2,7,9}. Applying `x ↦ 9 − x mod 12` to the original traversal gives 9,2,7,0. The score uses the original register for each resulting class. That gives A4 D4 G3 C3, the opening in reverse. Pitch inversion here and the slot relabellings in the middle answer different questions.

## Performance

Format 1 MIDI, four instrumental tracks plus conductor, 480 ticks per quarter, 6/8, 720,000 microseconds per quarter. Eleven bars last 23.76 seconds. Use sustained cello and viola patches on channels 1–2 and 3–4 (zero-based GM programs 42 and 41). Let the pairs overlap at the opening, the central exchange and the close. The generated file contains 40 note attacks. The client parses it again to verify pitch, timing, channel and release against the score. The file is a performance suggestion. MIDI verification does not evaluate sound quality.
