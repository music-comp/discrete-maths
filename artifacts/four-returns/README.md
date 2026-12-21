# Four Returns

*A miniature for bassoon, clarinet, oboe and flute* · 21 December 2026

[Play or download the original MIDI](Four-returns.mid) · [Complete annotated walk](walk.txt) · [Mathematical argument](../04-transport-and-holonomy.md) · [Research index](../README.md)

Start with the ear. Listen for the bassoon arriving on D as the opening four pitch classes reassemble. On the next pass a different instrument takes over the long chromatic ascent. The underlying progression repeats four times. By the last return, each instrument has climbed a complete octave.

This miniature was generated during Duncan McGreggor and Sofie's OTH investigation. Duncan's earlier woodwind sextet supplied the question about dyads. *Four Returns* is a separate four-part demonstration composed by choosing a starting stack, an ascending path to its successor inversion, a repeated sequence of base harmonies, sustained common tones and an instrumental assignment. The graph search finds a path. The scoring and pacing are additional choices.

## Listening score

The file is a Standard MIDI File, format 1, with a conductor track and four instrumental tracks, 480 ticks per quarter, 4/4 at 120 beats per minute. It lasts 68 quarter notes, or 34 seconds. The stored pitches are sounding pitches. For a written part apply the chosen instrument's transposition separately.

| Channel | Part | GM program, zero-based | Velocity | Start | Finish |
|---:|---|---:|---:|---|---|
| 1 | Bassoon | 70 | 78 | C3 | C4 |
| 2 | Clarinet | 71 | 70 | G3 | G4 |
| 3 | Oboe | 68 | 62 | D4 | D5 |
| 4 | Flute | 73 | 68 | A4 | A5 |

Assign sustained patches to these tracks if your DAW ignores General MIDI program changes. Import at the file tempo. Allow common tones to ring. Rearticulating each vertical chord masks the individual lines. This is a MIDI study. Players preparing a live performance would also need breathing and phrasing decisions.

Here is the whole piece as a compact instruction score. Start all parts together. Each digit names the one channel that rises a semitone. Keep the other three sounding. The groups of four digits make the pattern easy to read. Their spacing does not specify the rhythm.

| Phrase | Start | Changes | Return |
|---|---:|---|---|
| 1 | 0 s | 4234 3331 4231 | D3 A3 G4 C5 |
| 2 | 8 s | 2312 1114 2314 | G3 C4 A4 D5 |
| 3 | 16 s | 3143 4442 3142 | A3 D4 C5 G5 |
| 4 | 24 s | 1421 2223 1423 | C4 G4 D5 A5 |

With each phrase start at beat zero, changes 1 to 11 occur on beats 1 to 11. The penultimate harmony hangs for five beats. Change 12 lands on beat 16, simultaneously starting the next phrase. The last arrival at 32 seconds lasts two more seconds. This is the timing encoded by the original renderer. The sustained wait falls just **before** each return.

The digits rotate through the instruments because the same pitch class belongs to a different physical line each time. The oboe's three consecutive changes in phrase one pass to bassoon, flute, then clarinet. One way to hear the holonomy is to follow that figure.

## Reconstruct and check

From this directory run `sh ../reproduce.sh /path/to/mt-rs` with the [recorded checkout and prerequisites](../README.md#reproduce-the-results). It builds in a temporary location and compares the regenerated data with the archived originals. The Python renderer writes to its current directory. The replay runs it in scratch space.

| File | Role |
|---|---|
| [transport.rs](transport.rs) | Original experiment, exhaustive edge checks, ascending BFS and four laps |
| [walk.txt](walk.txt) | Graph totals followed by the initial position and 48 changes, with lap, step, MIDI tuple and recognised OTH name |
| [render.py](render.py) | Original standard-library Python renderer, including timing, markers and instrumentation |
| [Four-returns.mid](Four-returns.mid) | Original playable 698-byte composition |
| [check/Cargo.toml](check/Cargo.toml), [lockfile](check/Cargo.lock), [checker](check/src/main.rs) | Separate strict midly reader checking channel, attack times, pitches, matching releases, final silence and track length |

The checker reports 13 attacks per part, 52 total including the opening four notes. It checks note-on sequences and release pairing. Byte comparison additionally catches changes to timing, track metadata, note-offs and articulation. Neither check is a listening evaluation. Compiled binaries and Cargo target directories are unnecessary for preservation.

Original SHA-256 values

```text
31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0  Four-returns.mid
fff984696df138559666f633445ca7e04984794f95c4706a7c2fdb69f016fe29  walk.txt
```
