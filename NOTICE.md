# Attribution

The library is newly written, adapting the positive forward-distance rule and cyclic step calculation from music-comp/mt-rs. The checked general-purpose API and reconstruction are implemented for this crate.

- Historical chord witness: https://github.com/music-comp/mt-rs/blob/20c9f2ad846eb3126106c44b4f8b80bb6873fed3/src/chord/chord.rs, Chord::from_string. The distance formula traces to Reece McMillin (4eb377a529dcefdf7382c2c2480a9fc8fcb87b51); the historical file also reflects Ozan Kaşıkçı's error-handling revision (fbabefa).
- Current chord witness: https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/chord/mod.rs, Chord::from_string, maintained by Duncan McGreggor.
- Current cyclic witnesses: https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/fiber.rs, ChordScale::new, and https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/modes.rs, pc_chord_step_sequence, by Duncan McGreggor (87f3d08 and 7b1e8ca).
- The current repository license and the historical witness carry the MIT notice for Ozan Kaşıkçı. The crate's own 2026 music-comp MIT notice is in LICENSE.

- Scale prefix witness: https://github.com/music-comp/mt-rs/blob/20c9f2ad846eb3126106c44b4f8b80bb6873fed3/src/scale/scale.rs, `Scale::absolute_intervals`. The running-sum body traces to Tim van Cann (8e35eb6a029009118b9aa44ec9df750a88b8813e). The same behavior appears at https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/scale/mod.rs, maintained by Duncan McGreggor. The general checked prefix operation is newly implemented from this behavioral witness.
- Rotation witness: Duncan McGreggor's `rotate_steps` at https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/modes.rs (7b1e8ca2). This crate delegates rotation to the standard slice operation in its examples.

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
