# Getting started with a cycle of three-semitone steps

Start on middle C. Play four jumps of three semitones each, all going up.
You land on C again, an octave higher. How can a program keep track of
both the return to C and the rise in register?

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

Read those rows as E♭4, F♯4, A4 and C5. We chose C as position zero
and numbered the twelve positions in semitones. On the last jump,
`9 + 3` reaches 12. The function returns `(1, 0)`. The first number
is the **carry**, the number of octave boundaries crossed with direction.
The second is the new position. Add the carry to 4 and you get octave 5.

## Predict a downward crossing

Predict the first note if you start on C4 and go down three semitones.
Change the last argument in `translate_with_carry(12, position, 3)`
to `-3` and run `cargo run` again.

The first line is `position 9, register 3`. That's A3. A carry of −1
takes you into the previous octave. After four jumps you reach C3.

Keep the carry when updating the register. Discarding it makes a downward crossing appear to rise within the same register. Supply a positive period and a position in `0..period` to `translate_with_carry`.

For more, explore the [advanced studies](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/advanced-studies.md) or the [Four Returns example](https://github.com/music-comp/discrete-maths/tree/release/0.2.x/examples/four_returns). Run the example from a repository checkout with `cargo run --example four_returns`.
