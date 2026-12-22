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

The project is distributed under the MIT license. See LICENSE and NOTICE.md for attribution.
