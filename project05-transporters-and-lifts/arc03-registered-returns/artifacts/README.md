# Forty-Eight Steps

[First route · Four Returns](Forty-Eight-Steps.reference.mid) · [Second route · reverse tie order](Forty-Eight-Steps.mid) · [Original woodwind score](../../../artifacts/four-returns/README.md)

Both studies begin on C3 G3 D4 A4. Each string player climbs one octave. Only one player moves at a time, always by one semitone. Both performances take 19½ seconds. **The two routes have no intermediate voicing in common.**

## Listening together

Import either file at its own tempo. Compare the first six notes the harp plays after the opening chord. In the first version the violin at the top leads, followed by the viola. In the second, the cello and second violin alternate for six notes. Each harp note doubles the newly arrived pitch an octave higher. That turns the order of the voice leading into a line of its own.

Both files use a string quartet and harp, the same pulse and the same dynamic plan. The first is a new arrangement of the recorded route. It leaves the archived woodwind performance unchanged. The second uses a different shortest route. The eight central bars are an instruction score. Read one digit per eighth note, moving the named player one semitone up. Everyone else sustains.

| Player | 1 · Cello | 2 · Viola | 3 · Violin II | 4 · Violin I |
|---|---|---|---|---|
| Start | C3 | G3 | D4 | A4 |
| Finish | C4 | G4 | D5 | A5 |

| Bar | First route | Second route |
|---|---|---|
| 1 | Hold opening | Hold opening |
| 2 | 423433 | 131313 |
| 3 | 314231 | 241324 |
| 4 | 231211 | 132444 |
| 5 | 142314 | 413432 |
| 6 | 314344 | 413222 |
| 7 | 423142 | 241213 |
| 8 | 142122 | 241333 |
| 9 | 231423 | 244121 |
| 10 | Sustain | Sustain |

The files use format 1 MIDI, 480 ticks per quarter, 6/8 and 650,000 microseconds per quarter. Channels 1–5 use General MIDI programs 42, 41, 40, 40 and 46, zero-based. The generator verifies the saved events and decodes all 49 string voicings in each performance. Patch balance and musical effect are listening decisions.

## Why the routes diverge

The [external client](../slice01-registered-returns/artifacts/registered.rs) uses the packaged catalogue and checked integer connection. Search starts with the actual opening voicing and requires its exact upper-octave counterpart. Each allowed step raises the sum of the four pitches by one. The required sum rises by 48, so any successful 48-edge route is shortest.

The first search uses the catalogue’s original vertex numbering. Its output happens to agree with all 49 recorded tuples. The second search replaces each base vertex label v by 227 − v. It preserves every global state ID, physical edge, rank transport, octave carry, admissibility rule and goal. The search visits neighbours by ascending vertex number, so the second run sees available moves in reverse order. Both use the same discovery limit.

The second path diverges at the first move and rejoins only at the last. At corresponding intermediate steps even the unordered pitch-class sets differ. Since the pitch sum increases strictly by one at each step, an identical registered voicing cannot recur at a different step. This establishes two distinct minima. It does not count all such paths.

The [scoring code](../slice01-registered-returns/artifacts/performance.rs) receives the chosen paths after search. No musical quality score participates in choosing a route. [Replay both performances](../slice01-registered-returns/artifacts/README.md).
