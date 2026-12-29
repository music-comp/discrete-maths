# Attribution

The library is newly written, adapting the positive forward-distance rule and cyclic step calculation from music-comp/mt-rs. The checked general-purpose API and reconstruction are implemented for this crate.

- Historical chord witness: https://github.com/music-comp/mt-rs/blob/20c9f2ad846eb3126106c44b4f8b80bb6873fed3/src/chord/chord.rs, Chord::from_string. The distance formula traces to Reece McMillin (4eb377a529dcefdf7382c2c2480a9fc8fcb87b51); the historical file also reflects Ozan Kaşıkçı's error-handling revision (fbabefa).
- Current chord witness: https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/chord/mod.rs, Chord::from_string, maintained by Duncan McGreggor.
- Current cyclic witnesses: https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/fiber.rs, ChordScale::new, and https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/modes.rs, pc_chord_step_sequence, by Duncan McGreggor (87f3d08 and 7b1e8ca).
- The current repository license and the historical witness carry the MIT notice for Ozan Kaşıkçı. The crate's own 2026 music-comp MIT notice is in LICENSE.

- Scale prefix witness: https://github.com/music-comp/mt-rs/blob/20c9f2ad846eb3126106c44b4f8b80bb6873fed3/src/scale/scale.rs, `Scale::absolute_intervals`. The running-sum body traces to Tim van Cann (8e35eb6a029009118b9aa44ec9df750a88b8813e). The same behavior appears at https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/scale/mod.rs, maintained by Duncan McGreggor. The general checked prefix operation is newly implemented from this behavioral witness.
- Rotation witness: Duncan McGreggor's `rotate_steps` at https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/modes.rs (7b1e8ca2). This crate delegates rotation to the standard slice operation in its examples.

- Signed pitch witness: https://github.com/music-comp/mt-rs/blob/20c9f2ad846eb3126106c44b4f8b80bb6873fed3/src/note/pitch.rs, `Pitch::into_u8`. Its inherited history includes Ozan Kaşıkçı and Henry Sloan. Duncan McGreggor's corrected widened Euclidean reduction appears in https://github.com/music-comp/mt-rs/commit/1923fcf84f366769d9a6cc04210a3a811499d09f and at https://github.com/music-comp/mt-rs/blob/f2e07bba0cd460184f3bd1da4ebb594b2edda131/crates/mt/src/note/pitch.rs, `Pitch::as_u8`. The signed translation and carry operation is independently generalised from that arithmetic and the written-register decomposition in `note_from_spelling_and_absolute`; no source is copied.

## Original MIT notice

MIT License

Copyright (c) 2020 Ozan Kaşıkçı

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Canonical distance

The independently written `forward_distance` shares the checked positive-gap
rule and maps a full turn to zero. Behavioural witnesses include Duncan McGreggor's
[`NoteLetter::distance_to`](https://github.com/music-comp/mt-rs/commit/32763148d2bccac13d891648f5d1add5128bd461),
[`Interval::between`](https://github.com/music-comp/mt-rs/commit/42ece45a1ee4bfd267f1fcdfe6c6ccaf364179d1)
and [`Chord::identify`](https://github.com/music-comp/mt-rs/commit/263d1bca79f5f5a8c4ff55c4e53fe870a9e98cb8).
The inherited interval inversion convention traces to Henry Sloan's
[2020 change](https://github.com/music-comp/mt-rs/commit/a474afa0c43ff0fb9dc98222c25e971c136c6d21).
Its musical octave exception remains the caller's policy. The mathematical
operation returns zero for equal endpoints and has no octave exception.

## Finite circles

The general-purpose implementation is newly written from the mathematical
behaviour of the pinned mt-rs witnesses. The normal and prime ordering and
pair-class counting follow Duncan McGreggor's
[`PitchClassSet`](https://github.com/music-comp/mt-rs/blob/abd53eab409beec4a2286da0177a7af9ea616a05/crates/mt/src/set_class/mod.rs).
The T/I action and distinct images follow his
[quintal group operations](https://github.com/music-comp/mt-rs/blob/abd53eab409beec4a2286da0177a7af9ea616a05/crates/mt/src/quintal/group.rs).
Rooted distances generalise the search in
[`Chord::identify`](https://github.com/music-comp/mt-rs/blob/abd53eab409beec4a2286da0177a7af9ea616a05/crates/mt/src/chord/mod.rs).
The rotation and translated-template witnesses are his
[quintal modes](https://github.com/music-comp/mt-rs/blob/abd53eab409beec4a2286da0177a7af9ea616a05/crates/mt/src/quintal/modes.rs).
The [historical 0.7.3 source](https://github.com/music-comp/mt-rs/tree/2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef)
provides the unmodified comparison. No source code is copied. The mt-rs
license carries the Ozan Kaşıkçı MIT notice above. The music-comp MIT notice
for this crate is in LICENSE.

## Fixed-size subsets and exchanges

Duncan McGreggor's
[`enumerate_all` and `is_adjacent`](https://github.com/music-comp/mt-rs/blob/abd53eab409beec4a2286da0177a7af9ea616a05/crates/mt/src/quintal/base_space.rs)
provide examples of enumerating sets of four distinct pitch classes in
lexicographic order and identifying a single pitch-class exchange. The
[`PcChord` constructor](https://github.com/music-comp/mt-rs/blob/abd53eab409beec4a2286da0177a7af9ea616a05/crates/mt/src/quintal/types.rs)
validates the sorted distinct representation. The generic iterator and
allocation-free merge are newly written. The musical legality and
semitone-adjacency rules remain with mt-rs. The same Ozan Kaşıkçı and
music-comp MIT notices apply as recorded above.

## Ordered traversals

The ordered traversal operations are newly written generalisations of
Duncan McGreggor's mt-rs stack, inversion and voicing operations. Witnesses
include [stack identity](https://github.com/music-comp/mt-rs/blob/c5b8af857c3bfff3639cb44eff716b249dd5ce48/crates/mt/src/quintal/stack.rs),
[quintal inversion](https://github.com/music-comp/mt-rs/blob/87f3d086df0ca023aa904a87db2cde8c0ff364da/crates/mt/src/quintal/fiber.rs),
[OTH notation](https://github.com/music-comp/mt-rs/blob/ed64cf7236d2bb5c242081caef4f8030f85807ba/crates/mt/src/oth/mod.rs)
and [duality](https://github.com/music-comp/mt-rs/blob/478a563b6ed4c329c7b705ea8b8c9eb3e444e0fd/mt/src/quintal/duality.rs).
The historical [fork](https://github.com/music-comp/mt-rs/tree/20c9f2ad846eb3126106c44b4f8b80bb6873fed3)
predates these later stack operations. Musical legality, spelling and
physical voicing policy remain with the caller. The existing Ozan Kaşıkçı
MIT notice and the music-comp MIT license in LICENSE remain applicable.

## Indexed graph analysis

The independently written graph interface generalises Duncan McGreggor's
[base space](https://github.com/music-comp/mt-rs/blob/974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c/crates/mt/src/quintal/base_space.rs),
[distance metrics](https://github.com/music-comp/mt-rs/blob/974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c/crates/mt/src/quintal/distance.rs),
[geodesics](https://github.com/music-comp/mt-rs/blob/974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c/crates/mt/src/quintal/geodesics.rs)
and [betweenness](https://github.com/music-comp/mt-rs/blob/974b11e5bac1a1e2dd4ea4e0e192449bad2aae9c/crates/mt/src/quintal/centrality.rs)
witnesses. The original base space, distance, geodesics and Brandes
implementations appeared in commits ae7796a, 1ab8433, 57fab14 and 7ec728e
respectively. The profile was added in 073c5a3 and refactored in d2ce453.
Centrality was renamed in 17870a9 and its normalization corrected in 2e8cf1f.
The source moved in cc84e27 and later validation and finite operations were
updated in 87f3d08 and ed3680f. These graph modules postdate the historical
fork recorded above. Musical adjacency, labels and presentation remain in mt-rs.
The existing MIT notices remain applicable. Petgraph is used under its
published crate license.

## Assignment and layered optimisation

The independently written rank pairing and positional distance generalise
Duncan McGreggor's [voice assignment](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/src/voice_leading/mod.rs)
and [positional chord movement](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/src/quintal/fiber.rs).
The checked ranked-path operation generalises his
[harmonization Viterbi](https://github.com/music-comp/mt-rs/blob/24226d8cda266404ed5bc38cf1ba947bc31a769c/crates/mt/src/harmonize/viterbi.rs).
The musical witnesses remain in mt-rs and retain the MIT notices above.

## Finite choice and tied extrema

The independently written incidence index and tied maxima generalise the
ordered candidate selection, distance buckets and orbit maxima in Duncan
McGreggor's [harmonization candidates](https://github.com/music-comp/mt-rs/blob/3f873eb2b849ec1ae3678ae3febfdf7c19613aef/crates/mt/src/harmonize/candidates.rs),
[geodesic distribution](https://github.com/music-comp/mt-rs/blob/3f873eb2b849ec1ae3678ae3febfdf7c19613aef/crates/mt/src/quintal/geodesics.rs)
and [quartal centrality](https://github.com/music-comp/mt-rs/blob/3f873eb2b849ec1ae3678ae3febfdf7c19613aef/crates/mt/src/quartal/centrality.rs).
The [pivot chord join](https://github.com/music-comp/mt-rs/blob/3f873eb2b849ec1ae3678ae3febfdf7c19613aef/crates/mt/src/harmony/pivot.rs)
supplies an additional equality-join witness. Musical ordering and chord
construction remain with mt-rs. The MIT notices above remain applicable.
