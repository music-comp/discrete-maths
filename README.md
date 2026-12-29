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
next register. Follow the [getting-started guide](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/getting-started.md)
to explore a complete cycle.

## Explore

The [Four Returns example](https://github.com/music-comp/discrete-maths/tree/release/0.2.x/examples/four_returns)
checks how a finite circuit lifts into register. From a repository checkout,
run `cargo run --example four_returns`. Its assertions check the recorded
walk, graph, transport and return. See the [API reference](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/src/lib.rs)
for contracts on the individual modules.

The [advanced studies](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/advanced-studies.md)
explore finite actions, fibres and returns with small runnable programs.
For acoustics, compare [exact frequency ratios](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/src/ratio.rs)
with [distances on a tuning grid](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/src/logarithmic.rs).

The crate is available independently of mt-rs. It requires Rust 1.91 or later.
See [LICENSE](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/LICENSE)
and [NOTICE.md](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/NOTICE.md)
for licensing and the attribution of historical witnesses.
