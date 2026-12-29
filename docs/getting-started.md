# Getting started

How can a note return to C while rising an octave? Follow a small cycle and keep track of the register as well as the position.

## Create a project

Install Rust 1.91 or later with Cargo and Git. Create a fresh project.

```sh
cargo new first-cycle
cd first-cycle
```

Add the following dependency under `[dependencies]` in `Cargo.toml`. This release is still in preparation. The Git revision can be replaced with a published version when one becomes available.

```toml
music-comp-discrete-maths = { git = "https://github.com/music-comp/discrete-maths", rev = "39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b" }
```

## Follow a cycle

Replace `src/main.rs` with this program.

```rust
use music_comp_discrete_maths::cyclic::translate_with_carry;

fn main() {
    let mut position = 0;
    let mut register = 4_i64;
    for _ in 0..4 {
        let (carry, next) = translate_with_carry(12, position, 3).unwrap();
        register += carry;
        position = next;
        println!("position {position}, register {register}");
    }
}
```

Run `cargo run`. The program prints

```text
position 3, register 4
position 6, register 4
position 9, register 4
position 0, register 5
```

Positions count semitones from C in a twelve-step period. Each move adds three semitones. At the final move, position zero returns and the carry raises the register by one. The pair records both parts of the result.

## Predict a downward crossing

What happens if the shift is `-3` and the starting position is `0`? Predict the first line, then change the shift and run again. The first line is `position 9, register 3`. A negative carry moves into the previous register.

Keep the carry when updating the register. Discarding it makes a downward crossing appear to rise within the same register. Supply a positive period and a position in `0..period` to `translate_with_carry`.

For more, explore the [advanced studies](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/advanced-studies.md) or the [Four Returns example](https://github.com/music-comp/discrete-maths/tree/release/0.2.x/examples/four_returns). Run the example from a repository checkout with `cargo run --example four_returns`.
