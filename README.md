# The Discrete Mathematics of Music

[![CI](https://github.com/music-comp/discrete-maths/actions/workflows/ci.yml/badge.svg?branch=release%2F0.2.x)](https://github.com/music-comp/discrete-maths/actions/workflows/ci.yml?query=branch%3Arelease%2F0.2.x)
[![Coverage snapshot](https://img.shields.io/badge/coverage-89.76%25%20at%2039fe0a5-blue)](https://github.com/music-comp/discrete-maths/blob/planning/project04-acoustics/arc04-exact-interval-arithmetic/artifacts/replay.md)
[![crates.io](https://img.shields.io/crates/v/music-comp-discrete-maths.svg)](https://crates.io/crates/music-comp-discrete-maths)
[![docs.rs](https://docs.rs/music-comp-discrete-maths/badge.svg)](https://docs.rs/music-comp-discrete-maths)
[![MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/LICENSE)

[![Music Comp](https://avatars.githubusercontent.com/u/255628285?s=250)](https://avatars.githubusercontent.com/u/255628285)

Discrete mathematics for music, rhythms and other cyclic structures. Use it to
measure cyclic gaps, move through a collection with register carry, and work
with finite graphs and their lifted paths.

## Capabilities

Version 0.2.0 is in development on this branch.

| Name | Description | Introduced in |
|---|---|---|
| Cyclic movement | Measure gaps between notes or beats and count crossings of an octave or bar. | 0.1.0 |
| Patterns and sets | Find distinct rotations of a pattern or compare pitch sets under transposition and reflection. | 0.1.0 |
| Acoustics | Calculate harmonic frequencies, combine exact ratios and find the nearest pitch in a tuning. | 0.2.0 |
| Scalar transposition | Move by scale steps and track where each voice lands across octaves. | 0.2.0 |
| Voice assignment | Match voices between two chords to minimise total movement. | 0.1.0 |
| Graphs and paths | Find shortest routes and identify the points that lie on many of them. | 0.1.0 |
| Group actions | Find which permutations preserve a pattern and which transform it into another. | 0.2.0 |
| Fibres and transport | Compare how different paths to the same chord affect its voicing and register. | 0.2.0 |

## Try it

With Rust 1.91 or later and Git installed, add this dependency under
`[dependencies]` in a fresh Cargo project. The crate is in preparation, so
the dependency points to a source revision. Replace it with the published
version once available.

```toml
music-comp-discrete-maths = { git = "https://github.com/music-comp/discrete-maths", rev = "39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b" }
```

```rust
use music_comp_discrete_maths::cyclic::{forward_gap, translate_with_carry};

fn main() {
    let gap = forward_gap(12, 7, 2).unwrap();
    let (carry, position) = translate_with_carry(12, 7, i64::from(gap)).unwrap();
    assert_eq!((carry, position), (1, 2));
    println!("gap {gap}, position {position}, register change {carry}");
}
```

G to D spans seven semitones forward. The move crosses C, so D lies in the
next register.

## Explore

- [Getting started](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/getting-started.md)
  — Follow four steps from C4 to C5, then predict what happens going down.
- [Rust API documentation](https://docs.rs/music-comp-discrete-maths/0.1.0/music_comp_discrete_maths/)
  — Look up functions and types in the published 0.1.0 crate. See the
  [0.2 module index](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/src/lib.rs)
  for this branch.
- [Exact frequency ratios](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/src/ratio.rs)
  and [tuning grids](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/src/logarithmic.rs)
  — Compare a harmonic with the nearest pitch in a tuning.
- [Advanced studies](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/advanced-studies.md)
  — Use group actions, fibres and transport to see how two routes to G major
  can lead to different bass notes.
- [Four Returns](https://github.com/music-comp/discrete-maths/tree/release/0.2.x/examples/four_returns)
  — Play the [MIDI file](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/examples/four_returns/Four-returns.mid)
  to hear four voices return an octave higher. Run `cargo run --example four_returns`
  from the repository root to check the journey step by step.

## License and credits

[MIT license](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/LICENSE) ·
[Contributors and provenance](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/NOTICE.md)
