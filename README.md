# discrete-maths
The Discrete Mathematics of Music

A Rust library for cyclic coordinates, finite actions, scalar motion, fibres,
graph transport, bounded lifted search and acoustics.

- [Four Returns](#four-returns) follows four voices around a harmonic circuit.
  The finite ranks return to their starting positions while the players rise an octave.
- [Positive multiples and exact ratios](#positive-multiples-and-exact-ratios)
  builds a harmonic series and reduces the seventh harmonic to 7/4.
- [Explicit periodic grids](#explicit-periodic-grids) compares frequencies
  with a tuning whose steps can have unequal sizes.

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

In Open Tone Harmony (OTH), C–G–D–A is a quintal tetrad. Its four
distinct pitch classes give it cardinality four. Its construction is
quintal because each step in this stack is a fifth. In stack order the
pitch classes are 0, 7, 2, 9, giving three forward gaps of 7 semitones.
Equal endpoints make a full turn, so a repeated pitch class gives 12.

Sorting the pitch-class set gives 0, 2, 7, 9. The cyclic gaps of this
chord scale include the return to C. The quartal stack A–D–G–C gives
the same set, though its three perfect fourths each span 5 semitones.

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

let frame = finite_groups(7, NonZeroUsize::new(2).unwrap(), 1);
assert_eq!(frame.leading, 0..1);
assert_eq!(frame.groups, [1..3, 3..5, 5..7]);
assert_eq!(frame.trailing, 7..7);
assert_eq!(index_orbits(6, 2), [vec![0, 2, 4], vec![1, 3, 5]]);
```

## Signed distances and finite actions

A half-turn has two equally short directions. Choose its sign explicitly.
An index stores the distinct images supplied for each label, and a chain
stops as soon as a partial operation fails.

```rust
use music_comp_discrete_maths::cyclic::{centred_distance, HalfTurn};
use music_comp_discrete_maths::finite::{try_chain, OrbitIndex};

assert_eq!(centred_distance(12, 0, 6, HalfTurn::Negative), Ok(-6));
let index = OrbitIndex::new([("even", 0), ("odd", 1)], |&n| [n, n + 2, n + 4]);
assert_eq!(index.lookup(&4), Some(&"even"));
assert_eq!(index.invariant(&"odd", |n| n % 2), Some(1));
let trace = try_chain(1_i32, [2, 3], |s, n| s.checked_add(n).ok_or("overflow")).unwrap();
assert_eq!(trace, [1, 3, 6]);
```

## Computing symmetries of dyad pairings

Label the stack positions of C–G–D–A by slots 0 through 3. Pairing 0 is C–G / D–A.
There are three ways to partition the four pitch classes into two unordered dyads.
Relabel the slots with a four-cycle and a swap of two slots. These generate
all 24 permutations. The swap here is a permutation of slots, distinct
from a pitch transposition. Sort within each dyad and then sort the two
dyads to recognise the resulting pairing.

```rust
use music_comp_discrete_maths::group::{FiniteAction, GroupError, Permutation, PermutationGroup};

fn canonical(mut pairs: [[usize; 2]; 2]) -> [[usize; 2]; 2] {
    for pair in &mut pairs {
        pair.sort_unstable();
    }
    pairs.sort_unstable();
    pairs
}

fn main() -> Result<(), GroupError> {
    let pairings = [[[0, 1], [2, 3]], [[0, 2], [1, 3]], [[0, 3], [1, 2]]];
    let generators = [
        Permutation::new(vec![1, 2, 3, 0])?,
        Permutation::new(vec![1, 0, 2, 3])?,
    ];
    let group = PermutationGroup::new(4, &generators, 24)?;
    let action = FiniteAction::new(&group, 3, |g| {
        let images = pairings.iter().map(|pairs| {
            let image = canonical(pairs.map(|pair| pair.map(|i| g.images()[i])));
            pairings.iter().position(|p| *p == image).expect("a pairing")
        }).collect();
        Permutation::new(images).expect("relabeling is bijective")
    })?;

    assert_eq!(group.order(), 24);
    assert_eq!(action.stabilizer(0)?.len(), 8);
    assert_eq!(action.kernel().len(), 4);
    assert_eq!(action.image_size(), 6);
    let reversal = Permutation::new(vec![3, 2, 1, 0])?;
    assert!(action.kernel().contains(&reversal));
    let witness = action.witness(0, 1)?.expect("pairings are connected");
    assert_eq!(action.induced(witness).unwrap().apply(0), Some(1));
    let matches: Vec<_> = action.transporters(0, 1)?.collect();
    assert_eq!(matches.first().copied(), Some(witness));
    let mut images: Vec<_> = matches.iter().map(|g| g.images().to_vec()).collect();
    images.sort();
    assert_eq!(images, [
        vec![0, 2, 1, 3], vec![0, 2, 3, 1],
        vec![1, 3, 0, 2], vec![1, 3, 2, 0],
        vec![2, 0, 1, 3], vec![2, 0, 3, 1],
        vec![3, 1, 0, 2], vec![3, 1, 2, 0],
    ]);
    Ok(())
}
```

The transporter borrows all eight relabelings in group order. The example
sorts their image lists only to display the complete answer. Distinct
relabelings remain distinct even when they induce the same pairing map.

An action can also have separate orbits. A valid query between them returns
an empty iterator, while an invalid point returns an error immediately.

```rust
use music_comp_discrete_maths::group::{FiniteAction, GroupError, Permutation, PermutationGroup};

fn main() -> Result<(), GroupError> {
    let swap = Permutation::new(vec![1, 0])?;
    let group = PermutationGroup::new(2, std::slice::from_ref(&swap), 2)?;
    let action = FiniteAction::new(&group, 3, |g| {
        let mut images = g.images().to_vec();
        images.push(2);
        Permutation::new(images).unwrap()
    })?;
    assert_eq!(action.transporters(0, 1)?.count(), 1);
    assert_eq!(action.transporters(0, 2)?.count(), 0);
    assert!(matches!(action.transporters(0, 3), Err(GroupError::PointOutOfRange { .. })));
    Ok(())
}
```

The 24 elements are actual relabelings of notes. Eight fix the chosen
pairing, and four fix every pairing. The six distinct induced maps are the
permutations of the three pairings. The witness is an actual relabelling,
even when other relabellings induce the same map. In the pitch-class word
C G D A, inversion I₉ gives A D G C. Its slot reversal fixes all three
pairings and belongs to the kernel.

For pitch classes, the generators `x → x + 1` and `x → -x` modulo 12
generate the 24 transpositions and inversions. Apply each to every note
and sort to obtain the image set. This is a different action on a different
carrier. The group order divided by a set's stabiliser size gives its orbit
size.

Composition applies the right operand first. Invalid images, incompatible
degrees, insufficient closure limits and invalid action laws return
`GroupError`. A valid unreachable pair has no witness. The group limit counts
distinct elements including identity; it does not cap attempted products or
callback work. Degrees and carrier sizes must be materialisable in memory.
Action construction checks every pair of group elements.

## Chromatic and scalar motion

A chromatic T₁ raises each player by one semitone. A scalar t₁ moves
each player to the next member of the supplied collection. The distances
can differ between players. The order below is the order of the players,
while the collection stores its residues in ascending order.

```rust
use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};

let collection = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
let scale = PeriodicScale::new(&collection, 48).unwrap();
let opening = [48, 55, 62, 69];
assert_eq!(opening.map(|x| x + 1), [49, 56, 63, 70]); // T₁
let step = scale.map_voices(scale, &opening, 1, Some(0..=127)).unwrap();
assert_eq!(step.iter().map(|m| m.coordinate).collect::<Vec<_>>(), [50, 57, 67, 72]);
assert_eq!(step.iter().map(|m| m.carry).collect::<Vec<_>>(), [0, 0, 0, 1]);
assert_eq!(scale.map_voices(scale, &opening, 4, None).unwrap()
    .iter().map(|m| m.coordinate).collect::<Vec<_>>(), [60, 67, 74, 81]);
```

## Choosing an alignment

In *Four Returns*, two routes from C3 G3 D4 A4 meet the same pitch-class
collection with different sounding voices. Align C3 with C3 in the target
collection to obtain C3 A♭3 F4 B4. Align that same source C3 with B2
instead to obtain B2 F3 C4 A♭4. One target degree takes the latter to the
former. Raising only the target origin by an octave raises every destination
by an octave. Raising only the source origin lowers every destination by an octave.

```rust
use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};

let a = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
let b = CyclicSet::new(12, [0, 5, 8, 11]).unwrap();
let source = PeriodicScale::new(&a, 48).unwrap();
let at_c = PeriodicScale::new(&b, 48).unwrap();
let at_b = PeriodicScale::new(&b, 47).unwrap();
let opening = [48, 55, 62, 69];
let up = source.map_voices(at_c, &opening, 0, None).unwrap();
let down = source.map_voices(at_b, &opening, 0, None).unwrap();
assert_eq!(up.iter().map(|m| m.coordinate).collect::<Vec<_>>(), [48, 56, 65, 71]);
assert_eq!(down.iter().map(|m| m.coordinate).collect::<Vec<_>>(), [47, 53, 60, 68]);
assert_eq!(down.iter().map(|m| m.carry).collect::<Vec<_>>(), [-1, 0, 0, 0]);
let lower = down.iter().map(|m| m.coordinate).collect::<Vec<_>>();
let next = at_b.map_voices(at_b, &lower, 1, None).unwrap();
assert_eq!(next.iter().map(|m| m.coordinate).collect::<Vec<_>>(), [48, 56, 65, 71]);
assert_eq!(next.iter().map(|m| m.carry).collect::<Vec<_>>(), [1, 0, 0, 0]);
```

On a period of eight, the last member 5 steps forward to 8 and crosses
one period boundary. The reverse step crosses back.

```rust
use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};

let set = CyclicSet::new(8, [0, 3, 5]).unwrap();
let scale = PeriodicScale::new(&set, 0).unwrap();
let forward = scale.shift(5, 1).unwrap();
let backward = scale.shift(forward.coordinate, -1).unwrap();
assert_eq!((forward.coordinate, forward.carry), (8, 1));
assert_eq!((backward.coordinate, backward.carry), (5, -1));
```

Carries count changes in ambient period number, including when source and
target collections differ. Voice bounds, when supplied, include both
endpoints and apply to inputs and outputs. A failed voice mapping returns
its first failing index and no partial result.

## Choosing an origin above a chord

In *Four Returns*, the two routes to the midpoint give B2 F3 C4 A♭4
and C3 A♭3 F4 B4. One successor step takes the first voicing to the
second. Number the four states in the quintal family in successor order.
Two voicings represent the same state if shifting every voice by the same
whole number of octaves carries one to the other. Each family has four selected states
under this equivalence. At the opening, the quintal seed is C3 G3 D4 A4
and the quartal seed is A2 D3 G3 C4. The quartal family is counted
in predecessor order in its usual naming. Changing the direction alone does
not turn one seed into the other. Their union need not be transitive under
the scalar action.

The example uses positions in the voicing list as global state IDs. The
projection forgets the voicing and keeps the pitch-class set. A section chooses
one state over each base point. Its choice can serve as the origin for
relative coordinates. Choosing a different origin changes the labels.

```rust
use music_comp_discrete_maths::{
    fibre::{Projection, Torsor},
    group::{FiniteAction, Permutation, PermutationGroup},
    finite::CyclicSet,
    traversal::PeriodicScale,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let chord = CyclicSet::new(12, [0, 5, 8, 11])?;
    let scale = PeriodicScale::new(&chord, 47)?;
    let down = [47, 53, 60, 68];
    let up = down.map(|v| scale.shift(v, 1).unwrap().coordinate);
    assert_eq!(up, [48, 56, 65, 71]);

    let mut voicings = vec![down];
    for _ in 1..4 {
        let previous = *voicings.last().unwrap();
        voicings.push(previous.map(|v| scale.shift(v, 1).unwrap().coordinate));
    }
    assert_eq!(voicings[1], up);
    let projection = Projection::new(1, vec![0; voicings.len()])?;
    let section = projection.section(&[1])?;
    let cycle = Permutation::new(vec![1, 2, 3, 0])?;
    let group = PermutationGroup::new(4, &[cycle], 4)?;
    let action = FiniteAction::new(&group, 4, Clone::clone)?;
    let torsor = Torsor::new(&projection, 0, &action)?;
    let motion = torsor.relative(section.states()[0], 3)?;
    assert_eq!(torsor.apply(1, motion)?, 3);
    assert_eq!(motion.images()[1], 3);
    assert_eq!(torsor.relative(0, 3)?.images()[0], 3);
    assert_eq!(motion.images()[0], 2);
    assert_eq!(voicings[torsor.apply(1, motion)?], voicings[3]);
    Ok(())
}
```

The element returned by `relative` belongs to the source group. Applying it
to the chosen origin reconstructs the destination. To describe another state
from that origin, ask for `relative(origin, state)`. A projection can also
have empty or unequal fibres. Only a nonempty fibre with a free transitive
action admits a torsor. The action's local indices follow the ascending
global IDs returned by `Projection::fibre`.

## Two routes to G major

Start on C3 E3 G3. Go directly to G major, or visit F major first.
The connection specifies which registered voicing travels along each edge.
Here the direct route keeps the rank and the F-to-G edge exchanges ranks
zero and one. These are chosen maps for this example, with no claim that
they minimise voice motion. Each chord's list defines its rank order.

Global state IDs are positions in the projection input. The example groups
them by chord, although IDs may also be interleaved. Include both directions
of each edge with inverse maps. Destinations omit the starting chord.

```rust
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = [[48, 52, 55], [52, 55, 60], [55, 60, 64]];
    let f = [[48, 53, 57], [53, 57, 60], [57, 60, 65]];
    let g = [[47, 55, 62], [50, 55, 59], [55, 59, 62]];
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 0, 0, 1, 1, 1, 2, 2, 2])?;
    let id = Permutation::identity(3);
    let swap = Permutation::new(vec![1, 0, 2])?;
    let connection = Connection::new(&graph, &projection, [
        (0, 1, id.clone()), (1, 0, id.clone()),
        (1, 2, swap.clone()), (2, 1, swap),
        (0, 2, id.clone()), (2, 0, id),
    ])?;
    let indirect = connection.lift(0, &[1, 2])?;
    let direct = connection.lift(0, &[2])?;
    assert_eq!(indirect, [0, 3, 7]);
    assert_eq!(direct, [0, 6]);
    println!("{:?} -> {:?} -> {:?}", c[0], f[indirect[1] - 3], g[indirect[2] - 6]);
    println!("{:?} -> {:?}", c[0], g[direct[1] - 6]);
    assert_eq!(g[indirect[2] - 6], [50, 55, 59]);
    assert_eq!(g[direct[1] - 6], [47, 55, 62]);

    // Compare arrivals in G's coordinates, taking direct to indirect.
    let comparison = connection.compare(0, &[1, 2], &[2])?;
    assert_eq!(comparison.images(), [1, 0, 2]);
    let joined = connection.join(0, &[1], 1, &[2])?;
    assert_eq!(joined, connection.walk(0, &[1, 2])?);
    assert_eq!(connection.walk(0, &[1, 0])?, Permutation::identity(3));
    Ok(())
}
```

The comparison sends the direct arrival's rank to the indirect arrival's
rank for every starting voicing. An empty walk is the identity on its
starting fibre. A walk may revisit vertices. An invalid step or join returns
an error without a partial lift. Fibre sizes must agree across an edge,
including when both are zero. Different components may have different sizes.

## Counting returns along a chord map

Three chord labels C, F and G form a triangle of possible changes. A
fundamental walk starts at the forest root, crosses its designated chord
in increasing index order, and returns to the root. A graph-theory chord is
an edge outside the spanning forest. Here it is the F–G edge. The signed counts keep
track of direction and repetitions. A backtrack cancels. These counts alone
cannot recover the order of different loops.

```rust
use music_comp_discrete_maths::graph::{CycleBasis, Graph};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let basis = CycleBasis::new(&graph, Some(0))?;
    let walk = basis.walk(0)?;
    assert_eq!(walk, [0, 1, 2, 0]); // C → F → G → C
    let counts = basis.counts(walk[0], &walk[1..])?;
    assert_eq!(counts, [1, -1, 1]); // C–F, C–G, F–G
    assert_eq!(basis.boundary(&counts)?, [0, 0, 0]);
    assert_eq!(basis.coordinates(&counts)?, [1]);
    assert_eq!(basis.reconstruct(&[-2])?, [-2, 2, -2]);
    Ok(())
}
```

The boundary is incoming minus outgoing at each vertex. A closed walk has
zero boundary. Its chord coefficients determine its edge counts uniquely.

## Relabelling a return

A frame names the voicing ranks at one chord. A spanning tree connects the
chords without a cycle. Holonomy is the group of rank permutations obtained
by returning to a chosen chord along closed walks. Here the edge maps are
chosen for illustration. Each chord has two voicing ranks, and a return swaps them.
Changing their names preserves the lengths of the permutation's cycles.

```rust
use music_comp_discrete_maths::{
    fibre::Projection, graph::{CycleBasis, Graph},
    group::Permutation, transport::Connection,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (0, 2), (1, 2)])?; // C, F, G
    let projection = Projection::new(3, vec![0, 0, 1, 1, 2, 2])?;
    let id = Permutation::identity(2);
    let swap = Permutation::new(vec![1, 0])?;
    let connection = Connection::new(&graph, &projection, [
        (0, 1, swap.clone()), (1, 0, swap),
        (0, 2, id.clone()), (2, 0, id),
        (1, 2, Permutation::identity(2)), (2, 1, Permutation::identity(2)),
    ])?;
    let basis = CycleBasis::new(&graph, Some(0))?;
    let frames = connection.tree_frames(&basis)?;
    assert_eq!(frames[1].images(), [1, 0]); // Relabel F by exchanging its ranks.
    let flat = connection.reframe(&frames)?;
    let walk = basis.walk(0)?; // C, F, G, C
    let returned = flat.loop_map(walk[0], &walk[1..])?;
    assert_eq!(returned.images(), [1, 0]);
    assert_eq!(connection.holonomy(&basis, 0, 2)?.order(), 2);
    assert_eq!(flat.holonomy(&basis, 0, 2)?.order(), 2);
    Ok(())
}
```

The tree frames keep the root's labels and make tree edges identities.
The return still exchanges two ranks. The ranks are the supplied ordering
of voicings, with no inherent musical meaning.

## Find a shortest lifted route

A route follows base edges, but its arrival also depends on the edge maps.
The shortest route to a global state can therefore differ from the shortest
route to its base. Search counts distinct discoveries, including the endpoints.
A limit error leaves reachability undecided. A returned `None` proves that
the reachable states were exhausted.

```rust
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![0, 1, 2])?;
    let connection = Connection::new(&graph, &projection,
        graph.arcs().map(|(a, b)| (a, b, Permutation::identity(1))))?;
    assert_eq!(connection.shortest_lift(0, 2, 3)?, Some(vec![0, 2]));

    // A directional policy makes a lap increase a caller-defined register.
    let path = connection.shortest_lift_by(
        (0, 0u8), (0, 1u8), 4,
        |_, register| *register <= 1,
        |from, register, to| match (from, to) {
            (0, 1) | (1, 2) => Some(*register),
            (2, 0) => register.checked_add(1),
            _ => None,
        },
    )?;
    assert_eq!(path, Some(vec![(0, 0), (1, 0), (2, 0), (0, 1)]));
    Ok(())
}
```

The transition receives the source global ID, its register and the transported
target global ID. Returning `None` blocks the step. The validity predicate
filters generated pairs and checks both endpoints. Both policies must be
deterministic. The complete pair identifies a state, so a lap can return to
the same global ID at a different register. Base neighbours are considered in
ascending order, with first discovery breaking ties. The limit is a ceiling
on distinct valid discoveries and does not preallocate storage.

## Four Returns

Run the complete study from the crate directory.

```text
cargo run --locked --example four_returns
```

[Listen to Four Returns](examples/four_returns/Four-returns.mid) and follow
the [annotated transcript](examples/four_returns/walk.txt). The example uses
the included [catalogue](examples/four_returns/catalogue.txt).
*Four Returns* comes from Duncan McGreggor and Sofie's OTH investigation.
The supplied catalogue was extracted from mt-rs 0.8.0 at
`99dfc2d3467dce4cdadc79dd3065912e9bc434d5`. The transcript and MIDI preserve
the original composition. The example does not regenerate OTH spellings or MIDI.

### From the opening to a return

1. **Classify the opening.** The twelve transpositions and twelve inversions
   act on the 228 pitch-class sets of OTH tetrads. The opening `{0, 2, 7, 9}` has an orbit
   of 12 and a stabiliser of 2 in the order-24 group. The example applies
   a witness from the least catalogue representative to recover the opening.
   This pitch-class action differs from the slot action on dyad pairings above.
2. **Choose the voices.** A fibre contains the states over one pitch-class set.
   A section selects one state in each fibre. The quintal and quartal seeds
   give separate four-state families. A successor moves every player to the
   next member of the period-12 collection. The four states identify tuples
   related by a *common* octave shift. Voice slots remain in instrument order.
   The opening section is C3 G3 D4 A4, or `[48,55,62,69]`.
   Its successor is D3 A3 G4 C5, or `[50,57,67,72]`. The cyclic
   action is free and transitive on each family, so its torsor gives a unique
   relative move from the selected origin.
3. **Carry the voices.** Two sets are neighbours when three classes stay
   fixed and the remaining class moves one semitone. Across each edge the
   moving player keeps their slot. The full graph has 228 chords and 600 edges.
   Both directions and all eight representatives give 9,600 checks.
   Following the first half of the recorded lap gives `[48,56,65,71]`.
   Starting again and following the last half backwards gives
   `[47,53,60,68]`. One scalar successor takes the latter to the former.
4. **Examine the return.** A frame is the naming of local ranks at a chord.
   A spanning tree uses 227 edges. Each of the 373 remaining edges closes
   one fundamental cycle with the tree.
   Holonomy is the group of rank changes on closed walks. Common-tone
   transport gives order 4; keeping each local index fixed gives order 1.
   The signed semitone sum divided by 12 predicts the successor offset
   modulo four on every fundamental walk. Relabelling the tree frames makes
   its edge maps identities and preserves the return group at the root.
5. **Ask for the registered target `[50,57,67,72]`.** The base distance is zero because
   both voicings lie over the same chord. The full voices must move by
   `2 + 2 + 5 + 3 = 12` semitones. Each permitted move raises one voice
   one semitone, so the returned 12-move route attains the lower bound.
   Search retains the full tuple and checks that the MIDI pitches ascend
   strictly within 0–127 and match the selected voicing up to a common
   octave shift. The discovery ceiling is 1,000,000 states.
   A limit error leaves reachability undecided. Another shortest route
   would be equally valid.
6. **Play the chosen composition.** The example separately repeats the
   archived first lap's base destinations four times, carrying the voices
   and comparing all 49 tuples to the transcript. Bass returns are C D G A C.
   Each lap advances one scalar successor. Four laps recover the finite rank
   one octave higher, at `[60,67,74,81]`. The MIDI study assigns the
   physical lines to bassoon, clarinet, oboe and flute. The original uses
   sustained common tones and a wait before each return. Instrument
   transposition for written parts is separate from these sounding pitches.

The search demonstrates a shortest ascent. The archived base route specifies
the composition. Use the command above to reproduce both computations with
the packaged inputs.

## Carry an integer around a triangle

A finite return can hide a change of register. Give each directed edge an
offset for every source rank. The two tree edges preserve ranks and coordinates.
The closing edge swaps ranks and adds either zero or one. Its inverse subtracts
at the corresponding arriving rank. Two laps fix both ranks and add one.

```rust
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation,
    transport::{Connection, IntegerConnection},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    // The global IDs alternate between the three fibres.
    let projection = Projection::new(3, vec![0, 1, 2, 0, 1, 2])?;
    let id = Permutation::identity(2);
    let swap = Permutation::new(vec![1, 0])?;
    let finite = Connection::new(&graph, &projection, [
        (0, 1, id.clone()), (1, 0, id.clone()),
        (1, 2, id.clone()), (2, 1, id),
        (2, 0, swap.clone()), (0, 2, swap),
    ])?;
    let lifted = IntegerConnection::new(&finite, [
        (0, 1, vec![0, 0]), (1, 0, vec![0, 0]),
        (1, 2, vec![0, 0]), (2, 1, vec![0, 0]),
        (2, 0, vec![0, 1]), (0, 2, vec![-1, 0]),
    ])?;
    let lap = lifted.walk(0, &[1, 2, 0])?;
    assert_eq!(lap.permutation().images(), [1, 0]);
    assert_eq!(lap.offsets(), [0, 1]);
    let twice = lap.compose(&lap)?;
    assert_eq!(twice.permutation().images(), [0, 1]);
    assert_eq!(twice.offsets(), [1, 1]);
    assert_eq!(twice.apply(0, 7)?, (0, 8));

    // Traces use global IDs, while maps use local ranks.
    let trace = lifted.trace((0, 7), &[1, 2, 0, 1, 2, 0])?;
    assert_eq!(trace.last(), Some(&(0, 8)));
    let back = lifted.trace((0, 8), &[2, 1, 0, 2, 1, 0])?;
    assert_eq!(back.last(), Some(&(0, 7)));
    assert_eq!(twice.inverse()?.apply(0, 8)?, (0, 7));
    Ok(())
}
```

Whole-map walks check every prefix offset. A trace checks the actual
coordinate at each step. Either can fail independently when an intermediate
value exceeds the i64 range.

## Compare and find a registered return

On this triangle each fibre has four ranks. The closing edge cycles the
ranks and adds one period only when rank 3 wraps to rank 0. Four laps
therefore have the same finite map as zero laps, with a displacement of one.
The search retains the coordinate and finds the actual return.

```rust
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph,
    group::{FiniteAction, Permutation, PermutationGroup},
    transport::{Connection, IntegerConnection},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    // Global IDs interleave the fibres. Local rank i at vertex x has ID 3*i+x.
    let projection = Projection::new(3, [0, 1, 2].repeat(4))?;
    let id = Permutation::identity(4);
    let cycle = Permutation::new(vec![1, 2, 3, 0])?;
    let finite = Connection::new(&graph, &projection, [
        (0, 1, id.clone()), (1, 0, id.clone()),
        (1, 2, id.clone()), (2, 1, id),
        (2, 0, cycle.clone()), (0, 2, cycle.inverse()),
    ])?;
    let lift = IntegerConnection::new(&finite, [
        (0, 1, vec![0; 4]), (1, 0, vec![0; 4]),
        (1, 2, vec![0; 4]), (2, 1, vec![0; 4]),
        (2, 0, vec![0, 0, 0, 1]), (0, 2, vec![-1, 0, 0, 0]),
    ])?;
    let four_laps = [1, 2, 0].repeat(4);
    let zero = lift.walk(0, &[])?;
    let four = lift.walk(0, &four_laps)?;
    assert_eq!(zero.permutation(), four.permutation());
    assert_eq!(four.offsets(), [1; 4]);
    let comparison = lift.compare(0, &four_laps, &[])?;
    assert_eq!(comparison.apply(0, 0)?, (0, 1));

    // The complete finite transporter from rank 0 to itself contains only
    // the identity in this cyclic action. It cannot distinguish the laps.
    let group = PermutationGroup::new(4, &[cycle], 4)?;
    let action = FiniteAction::new(&group, 4, Clone::clone)?;
    let witnesses: Vec<_> = action.transporters(0, 0)?.collect();
    assert_eq!(witnesses, [&Permutation::identity(4)]);

    let path = lift.shortest_lift_by((0, 0), (0, 1), 32,
        |_, k| (0..=1).contains(&k), |_, _| true)?.unwrap();
    assert_eq!(path.len() - 1, 12);
    assert_eq!(path.last(), Some(&(0, 1)));

    // Shift the chosen representative of rank 0 at vertex 0 by two periods.
    let shifts = vec![vec![2, 0, 0, 0], vec![0; 4], vec![0; 4]];
    let rebased = lift.rebase(&shifts)?;
    let (_, k) = rebased.step((0, -2), 1)?;
    assert_eq!(k + shifts[1][0], 0);
    Ok(())
}
```

Rebasing requires a row per vertex and an entry per old local rank.
It evaluates each new offset in i128 before checking the i64 result and its
reverse. Reframing separately relabels ranks. Borrow the returned finite
connection when constructing the new integer connection.

Comparison checks the first walk, the second walk, and their common endpoint
before inversion and composition. A whole-map walk checks every prefix and
every rank. Search checks the start and goal before its budget, then examines
neighbours in ascending base order. The direction gate runs before the checked
step and validity runs afterward. A permitted overflowing step returns an
error. A limit error leaves reachability undecided. The budget counts distinct
complete states, including endpoints. For D discoveries, search stores O(D)
states plus a neighbour list and uses O(log(D + 1)) ordered comparisons per
candidate, in addition to step and policy costs.

Rebase checks all vertex rows before processing edges. It stores one new
offset per directed edge rank and performs linear arithmetic in their total
number, plus ordered edge and fibre lookups. Reframe validates and conjugates
the finite maps, then reindexes each offset once. It stores the new maps and
offsets, with permutation work linear in the sum of directed edge degrees,
plus the finite connection's validation and lookup costs.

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
