# discrete-maths
The Discrete Mathematics of Music

A small Rust library for positive forward distances and single-turn cyclic traversals. Its coordinates can describe pitch classes, rhythmic pulses or any equally spaced positions on a circle.

## Notes in order and as a set

C G D A has pitch classes 0, 7, 2, 9. Reading the notes in their supplied order gives three forward gaps of 7. Equal endpoints make a full turn, so a repeated pitch class gives 12.

For the chord scale, the canonical points are 0, 2, 7, 9. Their gaps include the return to C.

```rust
use music_comp_discrete_maths::cyclic::{cyclic_gaps, forward_gap, points_from_gaps};

assert_eq!(forward_gap(12, 7, 2).unwrap(), 7);
assert_eq!(forward_gap(12, 4, 4).unwrap(), 12);
let gaps = cyclic_gaps(12, &[0, 2, 7, 9]).unwrap();
assert_eq!(gaps, [2, 5, 2, 3]);
assert_eq!(points_from_gaps(12, 0, &gaps).unwrap(), [0, 2, 7, 9]);
```

## A rhythm on sixteen pulses

Attacks on 1, 4, 10 and 14 have durations of 3, 6, 4 and 3 pulses. Starting at pulse 10 and following the rotated durations crosses the end of the cycle.

```rust
use music_comp_discrete_maths::cyclic::{cyclic_gaps, points_from_gaps};

assert_eq!(cyclic_gaps(16, &[1, 4, 10, 14]).unwrap(), [3, 6, 4, 3]);
assert_eq!(points_from_gaps(16, 10, &[4, 3, 3, 6]).unwrap(), [10, 14, 1, 4]);
```

Points must lie within a positive period. Gap calculation requires strictly increasing points, while reconstruction preserves traversal order. Both array operations require a nonempty array. Reconstruction accepts positive gaps summing to exactly one period.

## Exclusive starts and rotations

A raw sequence need not close a cycle. Its exclusive starts sum only the
steps before each position. Zero steps can repeat a start, and the final step
is never added. An unrepresentable start returns an error.

```rust
use music_comp_discrete_maths::sequence::{exclusive_prefix_sums, PrefixError};

assert_eq!(exclusive_prefix_sums(&[2, 2, 1, 2, 2, 2, 1]).unwrap(), [0, 2, 4, 5, 7, 9, 11]);
assert_eq!(exclusive_prefix_sums(&[3, 0, 6, 4]).unwrap(), [0, 3, 3, 9]);
assert_eq!(exclusive_prefix_sums(&[u32::MAX, 1]).unwrap(), [0, u32::MAX]);
assert_eq!(exclusive_prefix_sums(&[u32::MAX, 1, 0]), Err(PrefixError::Overflow { index: 2 }));
```

Use the standard slice rotation for changing the starting step. Guard empty
recipes before taking a remainder. Repeated rotations can describe the same
word, so a caller can deduplicate them according to its own needs.

```rust
use std::collections::BTreeSet;

let steps = [2, 4, 2, 4];
let mut words = BTreeSet::new();
if !steps.is_empty() {
    for n in 0..steps.len() {
        let mut rotated = steps;
        rotated.rotate_left(n % steps.len());
        words.insert(rotated);
    }
}
assert_eq!(words.len(), 2);
```

## Zero distance and a complete turn

A canonical endpoint has zero distance to itself. A positive gap between
those same endpoints represents a full turn. Reverse the endpoints to obtain
the complementary distance, including at zero.

```rust
use music_comp_discrete_maths::cyclic::{forward_distance, forward_gap};

assert_eq!(forward_distance(12, 7, 2).unwrap(), 7);
assert_eq!(forward_distance(12, 2, 7).unwrap(), 5);
assert_eq!(forward_distance(12, 4, 4).unwrap(), 0);
assert_eq!(forward_gap(12, 4, 4).unwrap(), 12);
// A sixteen-pulse rhythm uses the same distance rule.
assert_eq!(forward_distance(16, 14, 1).unwrap(), 3);
```

## Signed translation and carry

Moving a coordinate returns its new position and the signed number of periods
crossed. On a sixteen-pulse grid, moving pulse 1 back three pulses lands on 14
in the previous bar.

```rust
use music_comp_discrete_maths::cyclic::translate_with_carry;

assert_eq!(translate_with_carry(16, 1, -3).unwrap(), (-1, 14));
assert_eq!(translate_with_carry(12, 2, 35).unwrap(), (3, 1));
assert_eq!(translate_with_carry(12, 4, 0).unwrap(), (0, 4));
```

The caller supplies the spelling and written octave. B-sharp in written
octave 3 sounds as C in octave 4, and C-flat in written octave 4 sounds as B
in octave 3.

```rust
use music_comp_discrete_maths::cyclic::translate_with_carry;

let (carry, pc) = translate_with_carry(12, 11, 1).unwrap();
assert_eq!((3 + carry, pc), (4, 0)); // B-sharp 3
let (carry, pc) = translate_with_carry(12, 0, -1).unwrap();
assert_eq!((4 + carry, pc), (3, 11)); // C-flat 4
```

The project is distributed under the MIT license. See LICENSE and NOTICE.md for attribution.
