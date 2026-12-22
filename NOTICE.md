# Attribution

The library is newly written, adapting the positive forward-distance rule and cyclic step calculation from music-comp/mt-rs. The checked general-purpose API and reconstruction are implemented for this crate.

- Historical chord witness: https://github.com/music-comp/mt-rs/blob/20c9f2ad846eb3126106c44b4f8b80bb6873fed3/src/chord/chord.rs, Chord::from_string. The distance formula traces to Reece McMillin (4eb377a529dcefdf7382c2c2480a9fc8fcb87b51); the historical file also reflects Ozan Kaşıkçı's error-handling revision (fbabefa).
- Current chord witness: https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/chord/mod.rs, Chord::from_string, maintained by Duncan McGreggor.
- Current cyclic witnesses: https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/fiber.rs, ChordScale::new, and https://github.com/music-comp/mt-rs/blob/f56c915b2afe715f7f21c0fb4fca24e4669d2d60/crates/mt/src/quintal/modes.rs, pc_chord_step_sequence, by Duncan McGreggor (87f3d08 and 7b1e8ca).
- The current repository license and the historical witness carry the MIT notice for Ozan Kaşıkçı. The crate's own 2026 music-comp MIT notice is in LICENSE.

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
