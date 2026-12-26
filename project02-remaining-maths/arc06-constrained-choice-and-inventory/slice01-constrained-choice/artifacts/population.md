# Source population and provenance

[Operation map](operations.md) · [Replay](README.md)

## Inherited witness

All 65 Rust files in 20c9f2ad846eb3126106c44b4f8b80bb6873fed3 agree with the Project08 Arc06 file register. Successors and retirement notes below retain its original references. The previous register's 161 current rows and its additions relative to the 153-file reference also match Git.

| Original | Recorded successor | Recorded disposition |
|---|---|---|
| `examples/hypnotic_techno.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/midi_cc_demo.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/nocturne.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/nocturne_duo.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/simple_midi_test.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/synth_chords.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `examples/techno_bass.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/bin/rustmt.rs` | `crates/mt-cli/src/cli.rs` | Command dispatch through cb053f5 and d906a88. Keep presentation and parsing. |
| `src/chord.rs` | `crates/mt/src/chord/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/chord/chord.rs` | `crates/mt/src/chord/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/chord/errors.rs` | `crates/mt/src/chord/errors.rs` | Type, parser or domain error. |
| `src/chord/number.rs` | `crates/mt/src/chord/number.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/chord/quality.rs` | `crates/mt/src/chord/quality.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/interval.rs` | `crates/mt/src/interval/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/interval/errors.rs` | `crates/mt/src/interval/errors.rs` | Type, parser or domain error. |
| `src/interval/interval.rs` | `crates/mt/src/interval/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/lib.rs` | `crates/mt/src/lib.rs` | Rust exports and workspace split. |
| `src/midi.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/builder.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/duration.rs` | `352a2b9` | Deleted rhythm and tempo calculations. See the timing disposition above. |
| `src/midi/event.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/export.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/file.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/error.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/player.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/ports.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/scheduler.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/midi/playback/timing.rs` | `352a2b9` | Deleted rhythm and tempo calculations. See the timing disposition above. |
| `src/midi/types.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `src/note.rs` | `crates/mt/src/note/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/errors.rs` | `crates/mt/src/note/errors.rs` | Type, parser or domain error. |
| `src/note/key_signature.rs` | `crates/mt/src/note/key_signature.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/note.rs` | `crates/mt/src/note/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/pitch.rs` | `crates/mt/src/note/pitch.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/note/pitch_symbol.rs` | `crates/mt/src/note/pitch_symbol.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale.rs` | `crates/mt/src/scale/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale/errors.rs` | `crates/mt/src/scale/errors.rs` | Type, parser or domain error. |
| `src/scale/mode.rs` | `crates/mt/src/scale/mode.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale/scale.rs` | `crates/mt/src/scale/mod.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/scale/scale_type.rs` | `crates/mt/src/scale/scale_type.rs` | Core family via e47c778 and d906a88. See the cyclic, coordinate and finite inventories. |
| `src/wasm/chords.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/mod.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/parsers.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/scales.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/types.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `src/wasm/utils.rs` | `c89d49a` | Retired JS boundary. Surviving chord and scale calculations are in the Rust owners below. |
| `tests/chord/test_chord.rs` | `crates/mt/tests/chord/test_chord.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_enharmonics.rs` | `crates/mt/tests/chord/test_enharmonics.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_number.rs` | `crates/mt/tests/chord/test_number.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_quality.rs` | `crates/mt/tests/chord/test_quality.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/chord/test_regex.rs` | `crates/mt/tests/chord/test_regex.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/interval/test_interval.rs` | `crates/mt/tests/interval/test_interval.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/midi_integration.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `tests/midi_playback_integration.rs` | `352a2b9` | Playback or MIDI encoding, demonstration or test retired. No current implementation to move. |
| `tests/note/test_key_signature.rs` | `crates/mt/tests/note/test_key_signature.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_note.rs` | `crates/mt/tests/note/test_note.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_notes_trait.rs` | `crates/mt/tests/note/test_notes_trait.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_pitch.rs` | `crates/mt/tests/note/test_pitch.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/note/test_pitch_symbol.rs` | `crates/mt/tests/note/test_pitch_symbol.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_additional_scales.rs` | `crates/mt/tests/scale/test_additional_scales.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_exotic_scales.rs` | `crates/mt/tests/scale/test_exotic_scales.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_regex.rs` | `crates/mt/tests/scale/test_regex.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/scale/test_scale.rs` | `crates/mt/tests/scale/test_scale.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |
| `tests/tests.rs` | `crates/mt/tests/tests.rs` | Corresponding regression suite in the workspace. Compare coverage by domain. |

## discrete-maths

In chronological order, compare tracked populations and every Rust blob across all six arcs, including the separate Arc03 compiler fix and new pin. A dot denotes the same blob as the preceding column. A dash denotes absence. Abbreviated blob IDs identify additions and replacements.

* 1 · `2f32bf25ec4bca03190626ffd6351d9b56ad703f` · 20 tracked paths, 13 Rust
* 2 · `a46a747a0a2c6034a7114f6289bcb81bff37591f` · 20 tracked paths, 13 Rust, 0 added, 0 removed, 2 changed
* 3 · `d289b5e39af572d84fdafc9ba6f81d337f7ff028` · 21 tracked paths, 14 Rust, 1 added, 0 removed, 1 changed
* 4 · `29e18aec828837c27ad007393bc532d0f360384b` · 21 tracked paths, 14 Rust, 0 added, 0 removed, 4 changed
* 5 · `5be77b7b7c152044044c8aa820a12455f922ac6e` · 21 tracked paths, 14 Rust, 0 added, 0 removed, 1 changed
* 6 · `1bfa7ed4e06366917add1433532d7e6c285614d9` · 23 tracked paths, 16 Rust, 2 added, 0 removed, 2 changed
* 7 · `0220731d96ba984ae447615925bac105fd734880` · 25 tracked paths, 18 Rust, 2 added, 0 removed, 2 changed
* 8 · `1f81cad2d9dc2170b55bd3da7fefd630ff0bfbae` · 28 tracked paths, 20 Rust, 2 added, 0 removed, 1 changed

| Path | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | Review area |
|---|---|---|---|---|---|---|---|---|---|
| `src/choice.rs` | - | - | - | - | - | - | - | ece7b31598 | Provider operations and exports |
| `src/cyclic.rs` | 1081ae073a | . | . | 478c0257ec | . | 7944c17d18 | . | . | Provider operations and exports |
| `src/finite.rs` | 203b10ba94 | . | . | . | . | 1865b8564c | . | . | Provider operations and exports |
| `src/finite/actions.rs` | - | - | - | - | - | f0b55d68fa | . | . | Provider operations and exports |
| `src/geometry.rs` | - | - | - | - | - | - | 8ec9225a2f | . | Provider operations and exports |
| `src/graph.rs` | b4e84ad8d2 | 01eb489da5 | aa55d453c3 | . | . | . | . | . | Provider operations and exports |
| `src/lib.rs` | aab31b7bf2 | . | . | . | . | . | 7a0a02b837 | 66b089985d | Provider operations and exports |
| `src/optimisation.rs` | eac5b641dc | . | . | . | . | . | . | . | Provider operations and exports |
| `src/sequence.rs` | 8b9d8b06a6 | . | . | d25d8ff0d3 | 7829c01267 | . | . | . | Provider operations and exports |
| `src/traversal.rs` | 88c90dedf8 | . | . | . | . | . | 27b825f1f6 | . | Provider operations and exports |
| `tests/choice.rs` | - | - | - | - | - | - | - | 991279f74b | Independent regression or fixture |
| `tests/cyclic.rs` | 7949e8e11a | . | . | 40cc389954 | . | . | . | . | Independent regression or fixture |
| `tests/finite.rs` | ffa9f33516 | . | . | . | . | . | . | . | Independent regression or fixture |
| `tests/finite_actions.rs` | - | - | - | - | - | 5cb98f25f7 | . | . | Independent regression or fixture |
| `tests/geometry.rs` | - | - | - | - | - | - | 63794fab8b | . | Independent regression or fixture |
| `tests/graph.rs` | 54bf693573 | ed479dd173 | . | . | . | . | . | . | Independent regression or fixture |
| `tests/induced.rs` | - | - | 4fc7296633 | . | . | . | . | . | Independent regression or fixture |
| `tests/optimisation.rs` | 850661dd11 | . | . | . | . | . | . | . | Independent regression or fixture |
| `tests/sequence.rs` | 3dd5b8337e | . | . | e39ca5d91b | . | . | . | . | Independent regression or fixture |
| `tests/traversal.rs` | aa398170f7 | . | . | . | . | . | . | . | Independent regression or fixture |

## mt-rs

In chronological order, compare tracked populations and every Rust blob across all six arcs, including the separate Arc03 compiler fix and new pin. A dot denotes the same blob as the preceding column. A dash denotes absence. Abbreviated blob IDs identify additions and replacements.

* 1 · `f56c915b2afe715f7f21c0fb4fca24e4669d2d60` · 187 tracked paths, 153 Rust
* 2 · `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef` · 189 tracked paths, 155 Rust, 2 added, 0 removed, 7 changed
* 3 · `201904aa3839ca167e4ec9439985611cf7d9b29a` · 197 tracked paths, 161 Rust, 6 added, 0 removed, 55 changed
* 4 · `e0481968d9b093d381e169a0305c89e002a05259` · 197 tracked paths, 161 Rust, 0 added, 0 removed, 1 changed
* 5 · `885b0715ac20e323bef38575f7308e9ab3d0d433` · 198 tracked paths, 162 Rust, 1 added, 0 removed, 3 changed
* 6 · `a14d71d15e627f5c074773c4616fb349b5ec3640` · 200 tracked paths, 164 Rust, 2 added, 0 removed, 2 changed
* 7 · `821d5e854f67ec9f2289cd4169c21d19714fa469` · 203 tracked paths, 167 Rust, 3 added, 0 removed, 3 changed
* 8 · `d8fb58e4e5c3e5a9a00e00102bd29ae1107118a4` · 203 tracked paths, 167 Rust, 0 added, 0 removed, 0 changed
* 9 · `20208ff39f0d3c8e5981d9ac38ea552891f9ca47` · 203 tracked paths, 167 Rust, 0 added, 0 removed, 6 changed
* 10 · `3f873eb2b849ec1ae3678ae3febfdf7c19613aef` · 203 tracked paths, 167 Rust, 0 added, 0 removed, 12 changed
* 11 · `09f777b32b39348d1e1c0659b973f0aad0865f9f` · 204 tracked paths, 167 Rust, 0 added, 0 removed, 8 changed

| Path | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | Review area |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `crates/mt-cli/src/cli.rs` | b7f080fb79 | 08216c454c | . | 08c9926813 | . | . | . | . | . | . | . | CLI parsing and rendering |
| `crates/mt-cli/src/cli/identify.rs` | 09fe27b17d | f462bc2f52 | . | . | . | . | . | . | . | . | . | CLI parsing and rendering |
| `crates/mt-cli/src/main.rs` | c57284f0bb | . | . | . | . | . | . | . | . | . | . | CLI parsing and rendering |
| `crates/mt-cli/tests/cli_tests.rs` | 579f49f76e | cc712c2d72 | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/examples/distance_matrix.rs` | 46a6fcf0f6 | . | c31529c120 | . | . | . | . | . | . | . | . | Examples and active MIDI |
| `crates/mt/examples/farthest.rs` | c878b9dd13 | . | 6c698466f9 | . | . | . | . | . | . | . | . | Examples and active MIDI |
| `crates/mt/examples/geodesic.rs` | 880d410ac9 | . | 607ca8a9b4 | . | . | . | . | . | . | . | . | Examples and active MIDI |
| `crates/mt/examples/harmonize_melody.rs` | 638ef6c821 | . | . | . | . | . | . | . | . | . | . | Examples and active MIDI |
| `crates/mt/examples/orbit_progression.rs` | b7bbd6f7eb | . | 6a4477489b | . | . | . | . | . | . | . | 1e7faf0661 | Examples and active MIDI |
| `crates/mt/examples/oth_ridge_verify.rs` | ed736a2c96 | . | 8e3f246129 | . | . | . | . | . | . | . | . | Examples and active MIDI |
| `crates/mt/examples/support/mod.rs` | 6aeac1b1e3 | . | . | . | . | . | . | . | . | . | . | Examples and active MIDI |
| `crates/mt/src/analysis/mod.rs` | f147eb3ef8 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/analysis/roman.rs` | 7e26075023 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/analysis/secondary.rs` | 5aa0aff5b8 | . | 8c161fc318 | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/chord/errors.rs` | 27c6559880 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/chord/mod.rs` | e08de26eb8 | . | e72d0f451d | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/chord/number.rs` | ad9168a108 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/chord/quality.rs` | a4bcb01a68 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/counterpoint/mod.rs` | af5600e7c3 | . | f9cb3a5c60 | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/figured_bass/mod.rs` | 02ef469580 | . | cded8202f1 | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/harmonize/candidates.rs` | e8102ed665 | . | 293b9507ab | . | . | . | . | . | . | 01e251bc8c | 0924e4a2f9 | Candidate choice and movement |
| `crates/mt/src/harmonize/canonicalize.rs` | 54e6145357 | . | . | . | . | . | . | . | . | . | . | Candidate choice and movement |
| `crates/mt/src/harmonize/functional.rs` | f1c15484c8 | . | . | . | . | . | . | . | . | . | 667e690dc7 | Candidate choice and movement |
| `crates/mt/src/harmonize/mod.rs` | 379a5f6f49 | . | 7e4d906b46 | . | . | . | . | . | . | . | d3dd8e8856 | Candidate choice and movement |
| `crates/mt/src/harmonize/viterbi.rs` | b8ee9d6f06 | . | 958d54977a | . | . | . | . | . | . | . | . | Candidate choice and movement |
| `crates/mt/src/harmony/common_tones.rs` | 1d159f1453 | . | ee70c9f73c | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/harmony/compatibility.rs` | a626404a72 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/harmony/diatonic.rs` | ccd08f8a17 | . | c08c98bf43 | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/harmony/mod.rs` | b7ad2b5830 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/harmony/pivot.rs` | c04465241d | . | 182e413068 | . | . | . | . | . | . | . | 65510c8b56 | Harmonic relations and actions |
| `crates/mt/src/interval/errors.rs` | 879709becc | . | . | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/interval/mod.rs` | af597a2eea | . | babae37040 | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/lib.rs` | 88b7eab8ab | . | . | . | . | . | . | . | . | . | . | Exports and library docs |
| `crates/mt/src/neo_riemannian/mod.rs` | b0e4a0b624 | . | 5508aed7c3 | . | . | . | . | . | f8ee930d1f | . | . | Harmonic relations and actions |
| `crates/mt/src/note/directed_tests.rs` | - | - | 253e6a470b | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/src/note/errors.rs` | e9b6ede7ac | . | . | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/note/key_signature.rs` | bbccdeb3b6 | . | 9edaab5a17 | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/note/mod.rs` | 8049701811 | . | 5179e9db9f | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/note/pitch.rs` | 97a9fc08bb | . | 06e2fef23d | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/note/pitch_symbol.rs` | 5cfaf0d644 | . | . | . | . | . | . | . | . | . | . | Written notes and interval rules |
| `crates/mt/src/note/register_tests.rs` | - | - | d5645bb338 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/src/oth/dyad.rs` | - | e6516746c4 | 8228ea25e7 | . | 8129529b1e | . | e5d3c0ae01 | . | . | . | . | Dyads, time and spelling |
| `crates/mt/src/oth/dyad_sequence.rs` | - | - | - | - | - | - | 4da9519501 | . | . | . | . | Dyads, time and spelling |
| `crates/mt/src/oth/dyad_space.rs` | - | - | - | - | 7d20a755f0 | a84f0e7406 | 78ad13807f | . | . | . | . | Dyads, time and spelling |
| `crates/mt/src/oth/held_dyad_space.rs` | - | - | - | - | - | 4e3cdb8965 | . | . | . | . | . | Dyads, time and spelling |
| `crates/mt/src/oth/identify.rs` | aeec4f71a0 | e77d22892e | e6ff009f5b | . | . | . | . | . | 7488e04cc5 | 11f9fd368b | . | Dyads, time and spelling |
| `crates/mt/src/oth/jazz.rs` | d85c4854c1 | 5cfeb81c90 | 1e2a4b67d9 | . | . | . | . | . | . | . | . | Dyads, time and spelling |
| `crates/mt/src/oth/mod.rs` | c318edfbd0 | bb6ff5dc43 | c70b2e1895 | . | d75a49dee7 | b7355a77b0 | dabc84724f | . | . | 859b4ab422 | . | Dyads, time and spelling |
| `crates/mt/src/oth/reading_frames.rs` | - | - | - | - | - | - | 9b5fc5d944 | . | . | . | . | Dyads, time and spelling |
| `crates/mt/src/quartal/centrality.rs` | 29c40dd8d3 | . | 29c49b7606 | . | . | . | . | . | . | . | 92d2ceb604 | Graph, stacks and geometry |
| `crates/mt/src/quartal/constructors.rs` | 7947a54917 | . | a93287c9ea | . | . | . | . | . | . | 2ade24c14e | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/conversion.rs` | 6d7db19cab | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/display.rs` | 69c64f248f | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/duality.rs` | 6e54d96661 | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/error.rs` | 5466b00d9f | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/functional.rs` | c71ee23165 | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/interval.rs` | 6f33a0d955 | . | d2c5dfdff9 | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/mod.rs` | c65d8a2e7b | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/modes.rs` | db7155db72 | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/orbit.rs` | 3ae28249e1 | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/types.rs` | c98c422c53 | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/verification.rs` | a314dca1ee | . | 1d4de7d748 | . | . | . | . | . | 4e9dfecc00 | . | . | Graph, stacks and geometry |
| `crates/mt/src/quartal/voicing.rs` | 9d8ad1da10 | . | . | . | . | . | . | . | . | caed9e8996 | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/base_space.rs` | 0b273d7862 | . | 16f240f1cf | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/centrality.rs` | 538de9da12 | . | 0e6d4df439 | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/constructors.rs` | 2ad45bd9f2 | . | c016a1afaa | . | . | . | . | . | . | 113e786e11 | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/display.rs` | 6ae41968e6 | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/distance.rs` | 3aea40de43 | . | ab327ff419 | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/duality.rs` | 8323de7b4f | . | bcb07e7c22 | . | . | . | . | . | . | d7de54c712 | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/error.rs` | 9f71f1dbdf | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/fiber.rs` | abf6bc1353 | . | 80648d47d7 | . | . | . | . | . | . | ffd9281e9e | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/functional.rs` | cb9627a301 | . | . | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/geodesics.rs` | 2f84f71f4f | . | 212d06048c | . | . | . | . | . | . | . | 1e51df8a37 | Graph, stacks and geometry |
| `crates/mt/src/quintal/group.rs` | cceef30d67 | . | 04ee3dafcd | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/mod.rs` | 875e27a52a | . | 4186368f38 | . | . | . | . | . | . | 536fa0755c | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/modes.rs` | eb59e4c76b | . | c901a13f92 | . | . | . | . | . | . | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/orbit.rs` | 5869da39b9 | . | 94ccc88ce5 | . | . | . | . | . | 9f9a938b96 | . | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/stack.rs` | 26f71f9b25 | . | 8bc83f6660 | . | . | . | . | . | . | 015386bf22 | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/types.rs` | cf73870931 | . | 91b4937235 | . | . | . | . | . | . | d1bf59845b | . | Graph, stacks and geometry |
| `crates/mt/src/quintal/verification.rs` | abe7fbe299 | . | 932a1d495e | . | . | . | . | . | 42b5ac17ff | . | . | Graph, stacks and geometry |
| `crates/mt/src/scale/errors.rs` | 6c1724b4bb | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/scale/mod.rs` | 07c7229658 | . | 824ce00aa2 | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/scale/mode.rs` | aeb2c93805 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/scale/scale_type.rs` | 8cd08a1106 | . | . | . | . | . | . | . | . | . | . | Harmonic relations and actions |
| `crates/mt/src/set_class/forte.rs` | 6cdfc71b38 | . | . | . | . | . | . | . | . | . | . | Finite sets and catalogues |
| `crates/mt/src/set_class/mod.rs` | ef8c7a9e5b | . | fcd149ddf0 | . | . | . | . | . | . | . | . | Finite sets and catalogues |
| `crates/mt/src/voice_leading/min_l1.rs` | 79fc5d944b | . | 4a63192e8e | . | . | . | . | . | . | . | . | Candidate choice and movement |
| `crates/mt/src/voice_leading/mod.rs` | ca3479a67d | . | 81129c0eeb | . | . | . | . | . | . | . | . | Candidate choice and movement |
| `crates/mt/tests/analysis/mod.rs` | a8f74f8178 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/analysis/test_roman.rs` | 4b009550da | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/analysis/test_secondary.rs` | 9633777fa5 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/chord/test_chord.rs` | 6761d3d357 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/chord/test_enharmonics.rs` | 7e100c3748 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/chord/test_identify.rs` | 3e808b0805 | . | 8fe748ead4 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/chord/test_number.rs` | ff3f56f459 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/chord/test_quality.rs` | 7059ec6dba | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/chord/test_regex.rs` | e640fb0b37 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/counterpoint/mod.rs` | 5570fcbcde | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/counterpoint/test_counterpoint.rs` | dbbfd813cd | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/coverage.rs` | 020eada9ec | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/dyad_sequence.rs` | - | - | - | - | - | - | 9bbaff2e76 | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/figured_bass/mod.rs` | 6deccc19b0 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/figured_bass/test_figured_bass.rs` | a306db2761 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/finite_actions.rs` | - | - | 9d06b1d841 | . | . | . | . | . | dcb121143e | . | . | Independent regression or fixture |
| `crates/mt/tests/harmonize/mod.rs` | 06e3655286 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/harmonize/test_harmonize.rs` | 6e2c4c4124 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/harmony/mod.rs` | e6a8f9c623 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/harmony/test_common_tones.rs` | 53f1326b39 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/harmony/test_compatibility.rs` | a963744df0 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/harmony/test_diatonic.rs` | 4a8d3f73e6 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/harmony/test_pivot.rs` | 07b9bc37d8 | . | . | . | . | . | . | . | . | . | 072ec63d0e | Independent regression or fixture |
| `crates/mt/tests/held_dyad_space.rs` | - | - | - | - | - | 757cb0c219 | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/identification_harmony.rs` | - | - | ebd2b2d937 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/interval/test_between.rs` | e67e5e643e | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/interval/test_compound.rs` | 0fd0628cbb | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/interval/test_interval.rs` | 452db64b19 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/neo_riemannian/mod.rs` | bf9ec682a8 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/neo_riemannian/test_nr.rs` | 2c24bc9b70 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/note/test_enharmonic.rs` | d8112fc66c | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/note/test_key_signature.rs` | f783ef9c80 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/note/test_note.rs` | 4cc2743c5b | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/note/test_notes_trait.rs` | c70c6d2b7b | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/note/test_pitch.rs` | bba1e58018 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/note/test_pitch_symbol.rs` | 9d335f2b3c | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/ordered_stack_identity.rs` | - | - | 137c46f0d5 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/oth/dyads.rs` | - | 639649dab5 | . | . | 045dd17081 | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/oth/mod.rs` | adb1bf31e9 | 501239651b | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/mod.rs` | 7ec6271417 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_centrality.rs` | d5699146c4 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_constructors.rs` | 2405f1b476 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_display.rs` | aaee171d64 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_duality.rs` | 11a288f5d8 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_functional.rs` | b91ccb8354 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_modes.rs` | bae2c6f80f | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_quartal_quintal_identity.rs` | fd432bf93b | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_root_constructors.rs` | 2a59d17182 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_types.rs` | 857f5ef579 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_verification.rs` | 6c165c6e8f | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quartal/test_voicing.rs` | a94d69bcf0 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/mod.rs` | 4718c06e6e | . | 2e8d601268 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/physical_voices.rs` | - | - | 29e868ec1d | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_base_space.rs` | a17f40d680 | . | 71fcdc98b0 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_centrality.rs` | ecd63d070a | . | 12f8bd0ef4 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_constructors.rs` | cb91425075 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_display.rs` | 883867c89d | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_distance.rs` | 65990856a3 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_distance_matrix.rs` | ac849dd26a | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_duality.rs` | 400dbf51f1 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_fiber.rs` | a7c63aa98b | . | 98a577f7e2 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_fiber_orbits.rs` | c9f6f92f71 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_geodesics.rs` | 422c3cca0d | . | 82458f261e | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_modes.rs` | 17a9132407 | . | 3d5b16c29a | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_orbit.rs` | c019074396 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_stack_contract.rs` | 2992a9139a | . | . | . | . | . | . | . | . | c9ba5d0b08 | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_types.rs` | 61ba27160b | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/quintal/test_verification.rs` | c831fcfabc | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/scale/test_additional_scales.rs` | d0e1be58f9 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/scale/test_exotic_scales.rs` | b5b994f1a7 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/scale/test_identify.rs` | b5e76c5a4a | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/scale/test_regex.rs` | d52a83d086 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/scale/test_scale.rs` | f99e8074b6 | . | 95b19b7ba5 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/set_class/mod.rs` | 17c4ef8f2e | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/set_class/test_set_class.rs` | 69f5958d9d | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/tests.rs` | a44695b476 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/voice_leading/mod.rs` | 57e3551a4b | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/voice_leading/test_min_l1.rs` | eda5adbd12 | . | 2f49e8c601 | . | . | . | . | . | . | . | . | Independent regression or fixture |
| `crates/mt/tests/voice_leading/test_voice_leading.rs` | 5a12f0e969 | . | . | . | . | . | . | . | . | . | . | Independent regression or fixture |
