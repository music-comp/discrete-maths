# Confluence

[Play the MIDI](confluence.mid) · [Rust score](confluence.rs) · [Replay instructions](README.md) · [Four Returns](../../../artifacts/four-returns/README.md)

A 51-second study for string quartet and four winds by Sophie, after *Four Returns* from Duncan McGreggor and Sofie’s OTH investigation. This is a companion on the planning branch. The crate ships the original piece.

## Give each quartet the same page

Put the strings on **C2 G2 D3 A3** and the winds on **A4 D5 G5 C6** in concert pitch. The strings have the quintal stack. The winds have its quartal dual. Ask the strings to follow the first circuit of *Four Returns* forwards, the winds to read its chord sets backwards. Keep three pitches still in each quartet. Move the remaining player by one semitone, upwards in the strings and downwards in the winds. Each move has exactly one solution in the chosen direction.

| Time | What to follow |
|---|---|
| 0:00 | Strings alone. Listen to the first violin lifting away from A3 while the cello waits. |
| 0:12 | Winds alone. The first change belongs to the clarinet. |
| 0:24 | Both return to their original positions. The first violin rises against the falling clarinet. |
| 0:28.5 | The two sets of pitch classes coincide halfway round. Listen for the distance still separating the quartets. |
| 0:36 | Both have returned to the opening set. Keep the new registers and begin another lap. |
| 0:40.5 | The same halfway set returns. The gap between first violin and bassoon has shrunk to a fourth. |
| 0:43.875 | The bassoon settles on D4. The first violin is still on C♯4. |
| 0:45.75 | The first violin rises to the D4 that the bassoon is already holding. Let the six surrounding parts fall away in pairs. |
| 0:49.875–0:51 | Hold just that D, on two instruments, to the cutoff. |

## The players’ instructions

Number the players from the bottom up. The string order is cello, viola, violin II, violin I. The winds are bassoon, clarinet, oboe, flute. At 80 crotchets per minute, count four bars of 4/4 per lap. Play changes at semiquaver offsets `4 7 9 12 17 24 32 35 38 42 46 52` from the downbeat. Sustain through a neighbour’s change. The solo laps have a short breath at the end. The two combined laps run together, with one extra bar for the final releases.

Each digit names the player who changes at the next offset. Use the first column of digits for each solo and both columns when the quartets come together.

| Quartet | First lap | Second lap |
|---|---|---|
| Strings ↑ | `4234 3331 4231` | `2312 1114 2314` |
| Winds ↓ | `2314 2333 4314` | `3142 3111 2142` |

| Combined step | String MIDI pitches | Wind MIDI pitches | Gap between inner voices |
|---|---|---|---|
| 0 | 36 43 50 57 | 69 74 79 84 | 12 |
| 6 | 36 44 53 59 | 68 72 77 83 | 9 |
| 12 | 38 45 55 60 | 67 72 74 81 | 7 |
| 18 | 41 47 56 60 | 65 71 72 80 | 5 |
| 24 | 43 48 57 62 | 62 69 72 79 | 0 |

There is a small pleasure in that last row. Read the pitches in opposite directions and you have **G C A D** twice, ignoring octaves. Only the D is in precisely the same place.

The score checks the 25 joint positions against the chosen circuit, the strings against the original registration displaced by an octave, and the two lap endings against signed scalar transposition. The two pitch-class sets coincide exactly when the step is divisible by six on this circuit. The sounding ranges touch for the first time at tick 29,280. The MIDI reader compares all 88 note pairs, their velocities and timings, every sounding joint position and the final cutoff at tick 32,640. Instrument balance and the impression of coming together are for the players and listener to judge.
