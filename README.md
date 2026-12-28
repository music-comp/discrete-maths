# discrete-maths
The Discrete Mathematics of Music

A small Rust library for positive forward distances and single-turn cyclic traversals. Its coordinates can describe pitch classes, rhythmic pulses or any equally spaced positions on a circle.

## Finite choices and tied maxima

Repeated rows retain their source positions, while a repeated key within
one row contributes only one incidence. Maxima retain every tying position.

```rust
// choice-incidence-example
use music_comp_discrete_maths::choice::{max_positions, IncidenceIndex};

let index = IncidenceIndex::new([vec![0, 7, 2, 9, 0], vec![0, 5, 10, 3]]);
assert_eq!(index.row_count(), 2);
assert_eq!(index.positions(&0), [0, 1]);
assert_eq!(index.positions(&7), [0]);
assert_eq!(max_positions(&[7, 2, 7]), [0, 2]);
```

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

## Finite sets on a circle

A set reduces its coordinates, removes duplicates and retains its period.
Translation moves every point by a signed shift. Reflection maps each point
to the shift minus that point. Both preserve cardinality.

```rust
use music_comp_discrete_maths::finite::{CyclicSet, distinct_rotation_indices, rooted_steps};

let rhythm = CyclicSet::new(16, [1, 4, 10, 14]).unwrap();
assert_eq!(rhythm.translated(-2).points(), [2, 8, 12, 15]);
assert_eq!(rhythm.reflected(0).points(), [2, 6, 12, 15]);

let template = CyclicSet::new(12, [0, 3, 6, 9]).unwrap();
let target = CyclicSet::new(12, [1, 7]).unwrap();
assert_eq!(template.translated_containing(&target).collect::<Vec<_>>(), [1, 4, 7, 10]);
assert_eq!(distinct_rotation_indices(&[2, 4, 2, 4]), [0, 1]);
assert_eq!(rooted_steps(12, 10, &[2, 5, 10]).unwrap(), [0, 4, 3]);
```

`normal_order` returns actual coordinates in cyclic order, minimizing span,
then all offsets, then the starting coordinate. `prime_form` compares
zero-based patterns for the set and its reflection. Pair counts fold each
unordered pair to its shorter distance, counting antipodes once.
`orbit` returns sorted distinct T/I images. Its enumeration can grow with
the period. The orbit of the empty set, individual actions and prime forms do not enumerate
the period. Template search is lazy and retains equivalent roots. Sets with
different periods cannot contain one another.

## Enumerating and exchanging points

Enumerate fixed-size subsets in lexicographic order without allocating.
For canonical slices, an exchange identifies the one removed and one added
point. The slice function requires a common domain and rejects unsorted or
repeated elements. The set method additionally checks the period.

```rust
use music_comp_discrete_maths::finite::{combinations, CyclicSet, single_exchange};

assert_eq!(combinations::<4>(12).count(), 495);
let attacks = CyclicSet::new(16, [1, 4, 10]).unwrap();
let moved = CyclicSet::new(16, [1, 5, 10]).unwrap();
assert_eq!(attacks.single_exchange(&moved), Some((4, 5)));
assert_eq!(single_exchange(&[1, 4, 10], &[1, 5, 10]), Some((4, 5)));
```

## Ordered traversals

A sixteen-pulse rhythm retains its starting cut and traversal order.

```rust
use music_comp_discrete_maths::traversal::{integrate, differences, walk};
let points = integrate(10, [4, 3, 3, 6]).unwrap();
assert_eq!(differences(10, points), Some([4, 3, 3, 6]));
assert_eq!(walk(16, 10, [4, 3, 3, 6]).unwrap(), [14, 1, 4, 10]);
// A free walk can cross several turns.
assert_eq!(walk(12, 0, [7, 7, 7]).unwrap(), [7, 2, 9]);
```

### Directed full visits and ordered lifts

The graph enumerates admissible paths in index order. The first path is
available without storing the other paths.

```rust
use music_comp_discrete_maths::traversal::DirectedPaths;

let ascending_routes = DirectedPaths::<3>::new(|a, b| b == a + 1);
assert_eq!(ascending_routes.first(), Some([0, 1, 2]));
assert_eq!(ascending_routes.paths().count(), 1);
```

Projection preserves the order and multiplicity of coordinates. A complete
cycle of four strict lifts moves each of four distinct residues by a period.

```rust
use music_comp_discrete_maths::geometry::{lift_steps, project};
use music_comp_discrete_maths::traversal::Direction;

let forward_trace = lift_steps(12, [7, 0, 9, 2], Direction::Forward, -24..=48, 4).unwrap();
assert_eq!(forward_trace[1], [9, 2, 12, 7]);
assert_eq!(forward_trace[4], [19, 12, 21, 14]);
assert_eq!(project(12, forward_trace[1]).unwrap(), [9, 2, 0, 7]);
```

## Indexed graphs

An undirected graph can model stations connected by direct routes. Vertex
indices stay fixed, including stations with no routes. Repeated edges and their
reversals count once. Neighbours are borrowed in ascending order.

```rust
use music_comp_discrete_maths::graph::Graph;

let routes = Graph::new(5, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
assert_eq!(routes.neighbors(0), Some([1, 2].as_slice()));
assert_eq!(routes.common_neighbors(1, 2), Some(vec![0, 3]));
assert_eq!(routes.distance(0, 3).unwrap(), Some(2));
assert_eq!(routes.distance(0, 4).unwrap(), None);
assert_eq!(routes.distances_and_counts_from(0).unwrap().counts, [1, 1, 1, 2, 0]);
assert_eq!(routes.shortest_paths(0, 3).unwrap(), [vec![0, 1, 3], vec![0, 2, 3]]);
assert_eq!(routes.passing_points(0, 3).unwrap(), [1, 2]);
```

Restrict a route map to selected stations. Local indices follow sorted parent
indices, including isolated stations.

```rust
use music_comp_discrete_maths::graph::Graph;

let routes = Graph::new(5, &[(0, 1), (1, 3), (0, 2), (2, 3)]).unwrap();
let subset = routes.induced_subgraph(&[3, 1, 0, 4, 1]).unwrap();
assert_eq!(subset.parent_vertices(), [0, 1, 3, 4]);
assert_eq!(subset.local_index(3), Some(2));
assert_eq!(subset.graph().shortest_paths(0, 2).unwrap(), [vec![0, 1, 2]]);
assert_eq!(routes.separators_between(0, 3).unwrap(), Some(vec![]));
assert_eq!(subset.graph().separators_between(0, 2).unwrap(), Some(vec![1]));
```

Distances and paths remain available when a path count exceeds `u64`.
Counting and betweenness return an error on overflow. Eccentricity and diameter
use the largest finite distance, and the center minimizes finite eccentricity.
Betweenness excludes endpoints and uses the full vertex count for normalization.

The graph stores adjacency in petgraph's compressed sparse row representation.
Its public interface uses stable integer positions. Common-neighbour queries
intersect two borrowed sorted slices in O(deg(a)+deg(b)) time and allocate only
the result. Invalid indices return None, and equal indices return their own
neighbours. Unit-cost Dijkstra supplies
distance labels, breadth-first traversal determines predecessor order, and a
temporary directed acyclic graph supports shortest-path enumeration and
counting. Enumeration can produce exponentially many paths.

## Assignment and ranked routes

The same integer operations can pair sensor readings or rank routes through
successive stations. Positional distance keeps the supplied order, while rank
assignment minimises absolute distance over all pairings. Routes retain candidate
indices, including equal-valued choices.

```rust
use music_comp_discrete_maths::optimisation::{
    positional_l1, rank_assignment, top_k_layered_paths,
};

assert_eq!(positional_l1(&[0, 10], &[9, 1]).unwrap(), 18);
let assignment = rank_assignment(&[0, 10], &[9, 1]).unwrap();
assert_eq!(assignment.target_indices(), &[1, 0]);
assert_eq!(assignment.total_cost(), 2);

let routes = top_k_layered_paths(&[2, 2, 1], 2, |_, from, to| {
    Some(from.abs_diff(to) as u64)
}).unwrap();
assert_eq!(routes[0].indices(), &[0, 0, 0]);
assert_eq!(routes[1].indices(), &[1, 0, 0]);
```

Costs are checked as `u64`, including extensions that do not survive pruning.
Equal-cost routes are ordered by candidate indices read from the last layer
backwards. The callback may omit an edge by returning `None`.

## Finite frames and cyclic positions

An offset leaves a prefix of ungrouped positions, followed by complete groups and a possible trailing remainder. Cyclic orbits instead visit each position once and omit the repeated closing position.

```rust
use music_comp_discrete_maths::{cyclic::index_orbits, sequence::finite_groups};
use std::num::NonZeroUsize;

fn main() {
    let frame = finite_groups(7, NonZeroUsize::new(2).unwrap(), 1);
    assert_eq!(frame.leading, 0..1);
    assert_eq!(frame.groups, [1..3, 3..5, 5..7]);
    assert_eq!(frame.trailing, 7..7);
    assert_eq!(index_orbits(6, 2), [vec![0, 2, 4], vec![1, 3, 5]]);
}
```

## Signed distances and finite actions

A half-turn has two equally short directions. Choose its sign explicitly.
An index stores the distinct images supplied for each label, and a chain
stops as soon as a partial operation fails.

```rust
use music_comp_discrete_maths::cyclic::{centred_distance, HalfTurn};
use music_comp_discrete_maths::finite::{try_chain, OrbitIndex};

fn main() {
    assert_eq!(centred_distance(12, 0, 6, HalfTurn::Negative), Ok(-6));
    let index = OrbitIndex::new([("even", 0), ("odd", 1)], |&n| [n, n + 2, n + 4]);
    assert_eq!(index.lookup(&4), Some(&"even"));
    assert_eq!(index.invariant(&"odd", |n| n % 2), Some(1));
    let trace = try_chain(1_i32, [2, 3], |s, n| s.checked_add(n).ok_or("overflow")).unwrap();
    assert_eq!(trace, [1, 3, 6]);
}
```

## Positive multiples and exact ratios

The multiples iterator calculates each floating-point product directly.
An octave reduction retains both the exact fraction and the number of
octaves removed.

```rust
use music_comp_discrete_maths::ratio::{multiples, PositiveRatio, RatioError};
use std::num::NonZeroU32;

fn main() -> Result<(), RatioError> {
    let terms: Vec<_> = multiples(110.0, 3)?.collect();
    assert_eq!(terms, [(1, 110.0), (2, 220.0), (3, 330.0)]);
    let seventh = PositiveRatio::octave(NonZeroU32::new(7).unwrap());
    assert_eq!(seventh.ratio(), PositiveRatio::new(7, 4)?);
    assert_eq!(seventh.periods(), 2);
    let below = PositiveRatio::new(3, 4)?.reduce(PositiveRatio::new(2, 1)?)?;
    assert_eq!((below.ratio(), below.periods()), (PositiveRatio::new(3, 2)?, -1));
    Ok(())
}
```

General reduction supports any positive rational period greater than one.
Exact intermediate components must fit in `u64`; an overflow is reported.
Floating products may round, while ratio reduction uses integer arithmetic.

## Logarithmic distances and equal divisions

A positive target is compared with a registered grid, retaining its signed
index and the signed base-two distance from the selected level. For example,
145 is closer to 200 than to 100 in logarithmic distance.

```rust
use music_comp_discrete_maths::logarithmic::{EqualDivision, log2_ratio};

let grid = EqualDivision::new(100.0, 2.0, 1).unwrap();
let nearest = grid.nearest(145.0).unwrap();
assert_eq!((nearest.index(), nearest.value()), (1, 200.0));
assert!(nearest.log2_error() < 0.0);
assert_eq!(log2_ratio(100.0, 200.0).unwrap(), -1.0);
let divisions = EqualDivision::new(440.0, 2.0, 12).unwrap();
assert_eq!(divisions.value(-24).unwrap(), 110.0);
```

Inputs must be positive and finite, the period greater than one, and the
number of divisions positive. Indices are signed `i32`. Levels can underflow
or overflow, and sufficiently fine grids can have coincident represented
levels. Nearest queries reject unresolved adjacent levels and return an exact
hit without requiring an out-of-range neighbour. When a decision needs an
unrepresentable neighbour, the query returns an error. Between distinct
represented levels, the exact products `target²` and `lo * hi` determine the
choice, with the lower level selected on equality. Non-binary powers and
realised levels are subject to floating-point rounding.

## Explicit periodic grids

Supply the ordered ratios in one period, beginning at one. The nearest
result retains the degree, signed period, flattened index and signed
base-two residual.

```rust
use music_comp_discrete_maths::logarithmic::PeriodicGrid;

let grid = PeriodicGrid::new(100.0, 2.0, &[1.0, 1.5]).unwrap();
let below = grid.nearest(76.0).unwrap();
assert_eq!((below.index(), below.degree(), below.period_index()), (-1, 1, -1));
assert_eq!(below.value(), 75.0);
assert!(below.log2_error() > 0.0);
assert_eq!(grid.nearest(180.0).unwrap().value(), 200.0);
```

The period must be finite and greater than one. Ratios must increase strictly
from one to below the period. The number of degrees and flattened indices
are limited by signed 32-bit registration. Realised values are rounded to
`f64`, and extreme levels may be unrepresentable or coincide. A nearest
query reports coincident selected neighbours and rejects out-of-range winners.
Distinct represented neighbours are compared using exact products, choosing
the lower level at equality. Power evaluation and multiplication may round
non-binary powers. The signed residual uses the realised level.
